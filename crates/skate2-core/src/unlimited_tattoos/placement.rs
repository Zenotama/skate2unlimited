use crate::custom_graphics::{Image, artwork::ink_bounds};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Placement {
    pub x: i16,
    pub y: i16,
    pub scale: i16,
    pub angle: i16,
    pub ink:i16,pub opacity:i16,pub mirror:bool,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            scale: 100,
            angle: 0,ink:0,opacity:100,mirror:false,
        }
    }
}

impl Placement {
    pub fn read(text: &str) -> Self {
        let mut values = text
            .strip_prefix("tattoo/1/")
            .unwrap_or_default()
            .split(',');
        let mut next = || values.next()?.parse::<i16>().ok();
        match (next(), next(), next(), next()) {
            (Some(x), Some(y), Some(scale), Some(angle)) => Self {
                x: x.clamp(-500, 500),
                y: y.clamp(-500, 500),
                scale: scale.clamp(33, 500),
                angle: angle.rem_euclid(360),
                ink:next().unwrap_or_default().clamp(0,5),
                opacity:next().unwrap_or(100).clamp(0,100),
                mirror:next()==Some(1),
            },
            _ => Self::default(),
        }
    }

    pub fn write(self) -> String {
        format!(
            "tattoo/1/{},{},{},{},{},{},{}",
            self.x, self.y, self.scale, self.angle,self.ink,self.opacity,u8::from(self.mirror)
        )
    }

    fn rotation(self) -> (f32, f32) {
        f32::from(self.angle).to_radians().sin_cos()
    }
}

pub(crate) struct Drag {
    values: [f32; 4],
}

impl Drag {
    pub fn new(p: Placement) -> Self {
        Self {
            values: [
                p.x.into(),
                p.y.into(),
                500. / f32::from(p.scale),
                p.angle.into(),
            ],
        }
    }

    pub fn step(&mut self, axes: [f32; 3], rotate: i32, aspect: f32, steps: f32) -> Placement {
        let [du, dv, ds] = axes.map(|v| {
            if v.is_finite() && v.abs() > 0.01 {
                v.clamp(-1., 1.)
            } else {
                0.
            }
        });
        let [x, y, inverse, angle] = &mut self.values;
        *x = (*x + du * 5. * steps).clamp(-500., 500.);
        *y = (*y + dv * 5. * steps).clamp(-500., 500.);
        *inverse = (*inverse - ds * 0.1 * steps).clamp(1., 15.);
        *angle = (*angle + rotate as f32 * 0.01_f32.to_degrees() * steps).rem_euclid(360.);
        let mut p = Placement {
            x: x.round() as i16,
            y: y.round() as i16,
            scale: (500. / *inverse).round() as i16,
            angle: (angle.round() as i16).rem_euclid(360),..Default::default()
        };
        let [w, h] = half_size(p, aspect);
        let (sin, cos) = p.rotation();
        let extents = [cos.abs() * w + sin.abs() * h, sin.abs() * w + cos.abs() * h];
        let fit = (0.5 / extents[0].max(extents[1])).min(1.);
        if fit < 1. {
            p.scale = (f32::from(p.scale) * fit).floor().max(33.) as i16;
            *inverse = 500. / f32::from(p.scale);
        }
        let [max_x, max_y] = extents.map(|size| ((0.5 - size * fit).max(0.) * 1000.) as i16);
        if p.x.abs() > max_x {
            p.x = p.x.clamp(-max_x, max_x);
            *x = p.x.into();
        }
        if p.y.abs() > max_y {
            p.y = p.y.clamp(-max_y, max_y);
            *y = p.y.into();
        }
        p
    }
}

fn half_size(p: Placement, aspect: f32) -> [f32; 2] {
    let scale = 0.34 * f32::from(p.scale) / 100.;
    [scale * aspect.min(1.), scale / aspect.max(1.)]
}

pub(super) struct Ink {
    pub(super) other:Option<(Box<Ink>,Placement,bool)>,
    pub image: Image,
    origin: [usize; 2],
    size: [usize; 2],
}

impl Ink {
    pub fn new(image: Image) -> Option<Self> {
        let (origin, end) = ink_bounds(&image)?;
        let size = std::array::from_fn(|i| end[i] - origin[i] + 1);
        Some(Self {
            other:None, image,
            origin,
            size,
        })
    }

    pub fn aspect(&self) -> f32 {
        self.size[0] as f32 / self.size[1] as f32
    }

    pub fn brush(&self, p: Placement) -> impl Fn([f32; 2]) -> [u8; 4] + '_ {
        let base=self.single(p);
        let other=self.other.as_ref().map(|(ink,place,over)|(ink.single(*place),*over));
        move |xy|{
            let pixel=base(xy);
            let Some((brush,over))=&other else{return pixel};
            let (a,b)=if *over{(brush(xy),pixel)}else{(pixel,brush(xy))};
            let front=u32::from(a[3])*255;
            let back=u32::from(b[3])*(255-u32::from(a[3]));
            let sum=front+back;
            if sum==0{return [0;4]}
            std::array::from_fn(|i|if i==3{(sum/255) as u8}else{((front*u32::from(a[i])+back*u32::from(b[i]))/sum) as u8})
        }
    }

    fn single(&self,p:Placement)->impl Fn([f32;2])->[u8;4]+'_ {
        let [w, h] = half_size(p, self.aspect());
        let (sin, cos) = p.rotation();
        let dx = f32::from(p.x) / 1000.;
        let dy = f32::from(p.y) / 1000.;
        move |[x, y]| {
            let (x, y) = (x - 0.5 - dx, 0.5 - y - dy);
            let u = 0.5 + (cos * x + sin * y) / (2. * w);
            let u=if p.mirror{1.-u}else{u};
            let v = 0.5 - (-sin * x + cos * y) / (2. * h);
            if !(0. ..1.).contains(&u) || !(0. ..1.).contains(&v) {
                return [0; 4];
            }
            let [x, y] = std::array::from_fn(|i| {
                self.origin[i] as f32
                    + ([u, v][i] * self.size[i] as f32 - 0.5).clamp(0., (self.size[i] - 1) as f32)
            });
            let (left, top) = (x as usize, y as usize);
            let (right, bottom) = (
                (left + 1).min(self.image.width - 1),
                (top + 1).min(self.image.height - 1),
            );
            let get = |x, y| self.image.pixels[y * self.image.width + x];
            let [a, b, c, d] = [
                get(left, top),
                get(right, top),
                get(left, bottom),
                get(right, bottom),
            ];
            let [sx, sy] = [x.fract(), y.fract()];
            let mut rgba:[u8;4]=std::array::from_fn(|i| {
                ((f32::from(a[i]) * (1. - sx) + f32::from(b[i]) * sx) * (1. - sy)
                    + (f32::from(c[i]) * (1. - sx) + f32::from(d[i]) * sx) * sy)
                    .round() as u8
            });
            if p.ink>0{
                let colour=[[22,22,26],[116,29,40],[29,59,103],[28,87,78],[99,60,39]][p.ink as usize-1];
                let amount=0.82+f32::from(rgba[1])*0.001;
                for i in 0..3{rgba[i]=(colour[i] as f32*amount) as u8;}
            }
            rgba[3]=(i32::from(rgba[3])*i32::from(p.opacity)/100) as u8;
            rgba
        }
    }
}

