//! Resolution-independent editor and travel HUD. Only the active rows occupy space.
use super::{
    Batch, IDENTITY,
    assets::{Assets, Font},
    glyph_quads, quad,
};
use skate2_core::ui::edit_skater::{EditSkaterMenu as Menu, EditSkaterView};
#[path="regional.rs"]
pub(super) mod regional;
type Color = [f32; 4];
const INK: Color = [0.025, 0.038, 0.054, 0.85];
const PANEL: Color = [0.115, 0.15, 0.19, 0.86];
const WHITE: Color = [0.98, 0.99, 1., 1.];
const DIM: Color = [0.70, 0.78, 0.82, 1.];
const LIME: Color = [0.80, 0.98, 0.28, 1.];
const DARK: Color = [0.045, 0.07, 0.075, 1.];

struct Canvas<'a> {
    offset: f32,
    assets: &'a Assets,
    font: &'a Font,
    size: (u32, u32),
    out: &'a mut Vec<Batch>,
}
#[path = "studio_text.rs"]
mod text_layout;
fn type_width()->f32 {
    match skate2_core::hud_theme::current().index(skate2_core::hud_theme::Setting::Type){
        2=>0.86,3=>1.10,_=>1.
    }
}
impl Canvas<'_> {
    fn hit(&mut self, x:f32, y:f32, w:f32, h:f32, row:usize, action:u16) {
        let x=x+self.offset;
        let vertices=quad(IDENTITY,[x,y,x+w,y+h],[0.;4],[0.;4],self.size,true);
        self.out.push(crate::desktop::target(vertices,row,action));
    }
    fn paint(&mut self, mut b: [f32; 4], uv: [f32; 4], c: Color, key: Option<&str>) {
        b[0] += self.offset;
        b[2] += self.offset;
        let vertices = quad(IDENTITY, b, uv, c, self.size, true);
        if let Some(last) = self.out.last_mut()
            && last.texture.as_deref() == key
            && !last.wrapped
        {
            last.vertices.extend(vertices);
        } else {
            self.out.push(Batch {
                texture: key.map(str::to_owned),
                wrapped: false,
                vertices,
            });
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.paint([x, y, x + w, y + h], [0., 0., 1., 1.], c, None);
    }
    fn image(&mut self, key: &str, x: f32, y: f32, w: f32, h: f32) {
        if let Ok(t) = self.assets.texture(key) {
            let name = t.name.clone();
            self.paint([x, y, x + w, y + h], [0., 0., 1., 1.], WHITE, Some(&name));
        }
    }
    fn measure(&self,s:&str,h:f32)->f32 {
        let f=self.font;
        let Some(cap)=f.metrics.mapped_glyph(72) else{return 0.};
        s.trim_start_matches('#').encode_utf16().filter_map(|u|f.metrics.mapped_glyph(u)).map(|g|g.advance).sum::<f32>()*h/cap.height*f.scale[0]/f.scale[1]*type_width()
    }
    fn text(&mut self,s:&str,x:f32,y:f32,h:f32,max:f32,c:Color)->f32 {
        self.row_text(s,x,y,h,max,c,false)
    }
    fn menu_row(&mut self, s:&str, x:f32, y:f32, base:f32, max:f32, color:Color, active:bool) {
        let target = base * skate2_core::hud_theme::current().menu_text();
        let height = text_layout::fit(target, self.measure(s,target), max);
        let top = y + (base - height) * 0.5;
        if !active && self.measure(s,height) > max {
            let label = text_layout::shorten(s,max,|t| self.measure(t,height));
            self.text(&label,x,top,height,max,color);
        } else {
            self.row_text(s,x,top,height,max,color,active);
        }
    }
    // Keep the numeric reading stationary, even when a long translation scrolls.
    fn slider_label(&mut self, s:&str, x:f32, y:f32, base:f32, max:f32, ink:Color, active:bool) {
        let Some((label, value)) = s.rsplit_once("  ").filter(|(_, v)| v.ends_with('%')) else {
            self.menu_row(s, x, y, base, max, ink, active);
            return;
        };
        let target = base * skate2_core::hud_theme::current().menu_text();
        let digits = self.measure("100%", target).max(self.measure(value, target)).max(1.);
        let h = target * (max * 0.32 / digits).min(1.);
        let width = self.measure(value, h);
        self.menu_row(label, x, y, base, max - digits * h / target.max(1.) - 6., ink, active);
        self.text(value, x + max - width, y + (base - h) * 0.5, h, width + 1., ink);
    }
    fn lines(&self,s:&str,h:f32,max:f32)->Vec<String> {
        text_layout::wrap(s,max,|t| self.measure(t,h))
    }
    fn row_text(&mut self,s:&str,x:f32,y:f32,h:f32,max:f32,c:Color,active:bool)->f32 {
        let font=self.font;
        let atlas=&self.assets.textures[&font.texture];
        let Some(cap)=font.metrics.mapped_glyph(72) else{return 0.};
        let width=self.measure(s,h);
        let sy=h/cap.height;
        let sx=sy*font.scale[0]/font.scale[1]*type_width();
        let units:Vec<_>=s.trim_start_matches('#').encode_utf16().collect();
        let shift=if active {
            thread_local! {static SCROLL:std::cell::RefCell<(String,std::time::Instant)>=std::cell::RefCell::new((String::new(),std::time::Instant::now()));}
            SCROLL.with(|state|{
                let mut state=state.borrow_mut();
                if state.0!=s { *state=(s.into(),std::time::Instant::now()); }
                let distance=(width-max).max(0.);
                let phase=state.1.elapsed().as_secs_f32()%(distance/36.+3.);
                ((phase-1.)*36.).clamp(0.,distance)
            })
        }else{0.};
        let origin=[x-shift,y-(cap.y_offset+font.metrics.ascent)*sy];
        for (mut b,mut uv) in glyph_quads(font,atlas,&units,[sx,sy],origin) {
            if b[2]<=x || b[0]>=x+max || b[2]<=b[0] {continue;}
            let du=(uv[2]-uv[0])/(b[2]-b[0]);
            if b[0]<x {uv[0]+=(x-b[0])*du;b[0]=x;}
            if b[2]>x+max {uv[2]-=(b[2]-x-max)*du;b[2]=x+max;}
            self.paint(b,uv,c,Some(&atlas.name));
        }
        width.min(max)
    }
    // Measure the union of the opaque texels in button_item's local space.
    // The arrow textures have different transparent margins in each direction.
    fn film_direction(&mut self,button:&str,x:f32,y:f32,alpha:f32,zoom:f32)->bool {
        let ids:&[i32]=match button {
            "UP"=>&[103],"DOWN"=>&[88],"LEFT"=>&[93],"RIGHT"=>&[98],
            "DPAD"=>&[107],"UPDOWN"=>&[103,88],"LEFTRIGHT"=>&[105],
            _=>return false,
        };
        let Some(movie)=self.assets.panel_motion.get("s1-pad") else{return false};
        let mut layers=Vec::new();
        let (mut left,mut top,mut right,mut bottom)=(f32::MAX,f32::MAX,f32::MIN,f32::MIN);
        for (i,&id) in ids.iter().enumerate() {
            let Some(shape)=movie.geometry.shape(id) else{return false};
            for e in &shape.elements {
                if i!=0 && e.texture_id==87 {continue;}
                let name=format!("s1-pad-{}",e.texture_id);
                let Some(t)=self.assets.textures.get(&name) else{return false};
                let Some(&[l,u,r,b])=self.assets.prompt_bounds.get(&name) else{return false};
                let m=e.texture_matrix;
                if m.a<=0. || m.d<=0. || m.b!=0. || m.c!=0. {return false;}
                let rect=[(l-m.tx)/m.a,(u-m.ty)/m.d,(r-m.tx)/m.a,(b-m.ty)/m.d];
                left=left.min(rect[0]);top=top.min(rect[1]);right=right.max(rect[2]);bottom=bottom.max(rect[3]);
                let (w,h)=(t.width as f32,t.height as f32);
                layers.push((name,rect,[l/w,u/h,r/w,b/h]));
            }
        }
        if layers.is_empty(){return false;}
        let scale=zoom*22./(right-left).max(bottom-top);
        let ox=x-(left+right)*scale*0.5;
        let oy=y-(top+bottom)*scale*0.5;
        for (name,[l,t,r,b],uv) in layers {
            self.paint([ox+l*scale,oy+t*scale,ox+r*scale,oy+b*scale],uv,[1.,1.,1.,alpha],Some(&name));
        }
        true
    }
    fn game_prompt(&mut self,game:usize,button:&str,bx:f32,base:f32,fill:Color,zoom:f32)->bool {
        let (id,num)=match button {
            "A"=>("a",174),"B"=>("b",171),"X"=>("x",168),"Y"=>("y",165),
            "START"=>("start",133),"BACK"=>("back",80),
            "RB"=>("r_bumper",127),"LB"=>("l_bumper",119),
            "RT"=>("r_trigger",115),"LT"=>("l_trigger",123),
            "RS"=>("stick_right",14),"LS"=>("stick_left",31),
            "L3"=>("l3_click",31),"R3"=>("r3_click",14),
            "UP"=>("dpad_up",102),"DOWN"=>("dpad_down",86),
            "LEFT"=>("dpad_left",92),"RIGHT"=>("dpad_right",97),"DPAD"=>("dpad",87),
            "UPDOWN"=>("dpad_updown",87),"LEFTRIGHT"=>("dpad_arrows",87),
            _=>return false,
        };
        let key=match game {
            5=>format!("s1-pad-{num}"),6=>format!("s3-pad-button_{id}"),
            _=>format!("button_{id}.texture"),
        };
        let Ok(t)=self.assets.texture(&key) else{return false};
        let Some(&[l,top,r,b])=self.assets.prompt_bounds.get(&t.name) else{return false};
        let name=t.name.clone();
        let uv=[l/t.width as f32,top/t.height as f32,r/t.width as f32,b/t.height as f32];
        let wide=matches!(button,"LB"|"RB"|"LT"|"RT"|"LEFTRIGHT");
        let center=bx+match button {"START"=>20.,_ if wide=>15.,_=>9.};
        let cy=base+6.;
        if game==5 && self.film_direction(button,center,cy,fill[3],zoom) {return true;}
        let max_w=if wide {31.}else{21.};
        let scale=zoom*(20./(b-top)).min(max_w/(r-l));
        let (w,h)=(scale*(r-l),scale*(b-top));
        self.paint([center-w*0.5,cy-h*0.5,center+w*0.5,cy+h*0.5],uv,
            [1.,1.,1.,fill[3]],Some(&name));
        if game==5 && matches!(button,"LS"|"RS"|"L3"|"R3") {
            self.text(button,center-self.measure(button,8.).min(17.)*0.5,cy-4.,8.,17.,WHITE);
        }
        if game==5 && wide && button!="LEFTRIGHT" {
            let size=8.;
            self.text(button,center-self.measure(button,size).min(w-2.)*0.5,cy-4.,size,w-2.,DARK);
        }
        true
    }
    fn prompt(&mut self,button:&str,bx:f32,base:f32,fill:Color) {
        use skate2_core::hud_theme::{current, Setting};
        let symbols=current().index(Setting::Symbols);
        let button=match button {"Start"=>"START","Back"=>"BACK",_=>button};
        if matches!(symbols,2|5|6) && self.game_prompt(symbols,button,bx,base,fill,1.) {return;}
        let w=match button { "START" => 40., _ if button.len()>1 => 30., _ => 18. };
        let ink=match symbols {
            0|3=>{
                let (key,uv)=super::studio_pins::button(symbols==3 || w>18.);
                self.paint([bx-1.,base-4.,bx+w+1.,base+16.],uv,fill,Some(key));
                DARK
            }
            4=>fill,
            _=>{self.rect(bx,base-3.,w,18.,fill);DARK}
        };
        let h = 10. * ((w-4.)/self.measure(button,10.).max(1.)).min(1.);
        let tw=self.measure(button,h);
        self.text(button,bx+(w-tw)*0.5,base+6.-h*0.5,h,tw+1.,ink);
    }
    fn bar(&mut self, x: f32, y: f32, width: f32, t: f32) {
        self.rect(x, y, width, 3., DIM);
        self.rect(x, y, width * t, 3., [0.18, 0.55, 0.57, 1.]);
        self.rect(x + width * t - 3., y - 4., 6., 11., WHITE);
    }
}
pub(super) fn draw(
    assets: &Assets,
    font: &Font,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    v: &EditSkaterView,
) {
    let prefs = skate2_core::hud_theme::current();
    let mut ink = INK;
    let accent = if prefs.menus() { ink[3] = prefs.opacity(); menus::accent() } else { LIME };
    let font = if prefs.menus() { menus::font(assets).unwrap_or(font) } else { font };
    let mut c = Canvas {
        offset: 0.,
        assets,
        font,
        size,
        out,
    };
    let side = if prefs.right() { 828. + 2. * super::hud_themes::extra(size) } else { 0. };
    let count = v.rows.len();
    let grid = v.menu.movie_mode() == "thumbs";
    let adjusting = matches!(v.menu, Menu::GraphicAdjust | Menu::TattooAdjust);
    let selected = v.rows.get(v.selected);
    let lines = if grid {
        count.div_ceil(4).clamp(1, 4)
    } else {
        count.clamp(1, 10)
    };
    let step = if grid { 88. } else { 40. };
    let start = if grid {
        v.window_start
    } else {
        v.selected
            .saturating_sub(5)
            .min(count.saturating_sub(lines))
    };
    let top = if v.source_filter.is_some() {
        137.
    } else {
        108.
    };
    let bottom = if v.colour_picker.is_some() {
        443.
    } else {
        top + step * lines as f32
    };
    let title = match v.menu {
        Menu::EditSkaterMain => "Edit Skater",
        Menu::Slappys => "Clothing",
        Menu::BackAlleyPete => "Body",
        _ => &v.title,
    };
    crate::desktop::page("EDIT SKATER", title, v.selected, if grid {4} else {1});
    if prefs.studio_layout()!=0 {
        menus::layouts::sections::skater(&mut c,v,title);
        return;
    }
    c.offset = side;
    c.assets.package_motion.focus("picker",v.selected);
    let package = menus::screens::movies::specialized::Skater::open(&mut c, title);
    if let Some(page)=&package {
        c.offset=page.offset;
    } else if !menus::packages::surface(&mut c, [34.,42.,384.,bottom-32.]) {
        c.rect(34., 42., 384., bottom - 32., ink);
        c.rect(34., 42., 4., 48., accent);
    }
    if package.is_none() {
        if prefs.menus() {
            c.text("EDIT SKATER", 52., 49., 9., 250., accent);
            c.text(title, 52., 65., 19., 279., WHITE);
        } else {
            c.text(title, 52., 58., 21., 279., WHITE);
        }
    }
    if count > 0 {
        c.text(
            &format!("{:02} / {:02}", v.selected + 1, count),
            337.,
            63.,
            11.,
            68.,
            if package.is_some() && prefs.menu_game()==1 {DARK}else{DIM},
        );
    }
    c.rect(50., 93., 350., 1., PANEL);
    if let Some(source) = v.source_filter {
        c.text("COLLECTION", 52., 108., 10., 110., DIM);
        c.text(source, 170., 106., 13., 180., accent);
        c.text("X", 380., 106., 12., 22., WHITE);
    }
    if let Some(picker) = &v.colour_picker {
        wheel(&mut c, size, ink, picker.colour);
    } else if count == 0 {
        c.text("No items available", 53., top + 10., 15., 315., DIM);
    } else {
        for (k, row) in v
            .rows
            .iter()
            .skip(start)
            .take(if grid { 16 } else { lines })
            .enumerate()
        {
            let active = k + start == v.selected;
            let fg = if active { DARK } else { WHITE };
            let y = top + step * (if grid { k / 4 } else { k }) as f32;
            if grid {
                let x = 50. + 88. * (k % 4) as f32;
                c.hit(x, y, 84., 84., k+start, 0x1000);
                c.rect(x, y, 84., 84., if active { accent } else { PANEL });
                if let Some(page) = &package {
                    let _ = page.tile(&mut c, x, y, active);
                }
                c.rect(x + 3., y + 3., 78., 78., [0.22, 0.26, 0.29, 1.]);
                if let Some(path) = &row.texture {
                    c.image(path, x + 5., y + 5., 74., 74.);
                } else {
                    c.text(&row.title, x + 8., y + 35., 12., 68., WHITE);
                }
                if row.is_new {
                    c.text("NEW", x + 6., y + 6., 9., 50., accent);
                }
                if row.favorite == Some(true) {
                    c.rect(x + 51., y + 5., 28., 14., ink);
                    c.text("FAV", x + 54., y + 7., 9., 23., accent);
                }
                if row.status == "owned" {
                    c.rect(x + 8., y + 74., 12., 3., accent);
                }
                continue;
            }
            if !adjusting && row.status != "disabled" { c.hit(44.,y,363.,37.,k+start,0x1000); }
            if active && !adjusting {
                if prefs.menu_game()!=0 {
                    menus::packages::select(&mut c, [44.,y,363.,37.]);
                } else {
                    c.rect(44., y, 363., 37., accent);
                }
            }
            let name = if v.menu == Menu::EditSkaterMain {
                match k + start {
                    0 => "Body",
                    3 => "Style",
                    5 => "Browse by game",
                    _ => &row.title,
                }
            } else if v.menu == Menu::Gestures && k + start >= count.saturating_sub(4) {
                // Native direction rows use controller sprites as their titles.
                ["D-pad Up", "D-pad Right", "D-pad Left", "D-pad Down"][k + start - count.saturating_sub(4)]
            } else {
                &row.title
            };
            if adjusting {
                if let Some(button)=["RS","LS","LB","RB","Y"].get(k) {
                    c.prompt(button,54.,y+12.,WHITE);
                }
                c.menu_row(name, 102., y + 11., 15., 285., WHITE, active);
                continue;
            }
            if row.status == "disabled" {
                let muted = if active { DARK } else { DIM };
                c.menu_row(name, 56., y + 11., 15., 183., muted, active);
                c.menu_row(&row.subtitle, 251., y + 12., 13., 142., muted, active);
                continue;
            }
            let slider = row.kind == "morph" || row.kind == "slider";
            let value = !row.subtitle.is_empty() || !row.colours.is_empty() || slider;
            if v.menu.jewelry_group() && !row.subtitle.is_empty() {
                let label = format!("< {} >", row.subtitle);
                let right = c.measure(&label, 13.).min(141.);
                let available = 322. - right;
                let height = 15. * prefs.menu_text();
                let h = height * (available / c.measure(name, height).max(1.)).min(1.);
                c.text(name, 56., y + 11. + (15. - h)*0.5, h, available + 1., fg);
                c.text(&label, 392. - right, y + 12., 13., right + 1., if active { DARK } else { accent });
                continue;
            }
            if slider {
                c.slider_label(name, 56., y + 11., 15., 188., fg, active);
            } else {
                c.menu_row(name, 56., y + 11., 15., if value { 183. } else { 332. }, fg, active);
            }
            if !row.colours.is_empty() {
                let index = row.value.max(0) as usize;
                let first = index
                    .saturating_sub(3)
                    .min(row.colours.len().saturating_sub(7));
                for (j, rgb) in row.colours.iter().skip(first).take(7).enumerate() {
                    let x = 248. + j as f32 * 21.;
                    if first + j == index {
                        c.rect(x - 2., y + 8., 20., 20., WHITE);
                    }
                    let [r, g, b] = rgb.map(|v| f32::from(v) / 255.);
                    c.rect(x, y + 10., 16., 16., [r, g, b, 1.]);
                }
            } else if slider {
                let divisor = if row.kind == "slider" { 10. } else { 100. };
                let t = (row.value as f32 / divisor).clamp(0., 1.);
                c.bar(257., y + 17., 131., t);
            } else if !row.subtitle.is_empty() {
                // Reclaim unused label space before shrinking long item names.
                let label = format!("< {} >", row.subtitle);
                let width = c.measure(&label, 13.);
                let left = (72. + c.measure(name, 15.)).min(251.);
                let x = (392. - width).clamp(left, 251.);
                let available = 393. - x;
                let h = 13. * (available / width.max(1.)).min(1.);
                c.text(&label, x, y + 12. + (13. - h) * 0.5, h, available + 1.,
                    if active { DARK } else { accent });
            }
        }
        if count > if grid { 16 } else { lines } {
            let total = if grid { count.div_ceil(4) } else { count };
            let offset = if grid { start / 4 } else { start };
            let unit = (bottom - top) / total as f32;
            c.rect(
                411.,
                top + offset as f32 * unit,
                3.,
                (unit * lines as f32).max(4.),
                accent,
            );
        }
    }
    if let Some(row) = selected {
        let desc = if row.description == row.title {
            ""
        } else {
            row.description.as_str()
        };
        let mut lines = c.lines(desc, 12., 348.);
        if lines.len() > 3 {
            let tail = lines[2..].join(" ");
            lines.truncate(2);
            lines.push(text_layout::shorten(&tail, 348., |t| c.measure(t, 12.)));
        }
        let info = bottom + 16.;
        let height = if grid { 44. } else { 8. }
            + if desc.is_empty() {
                0.
            } else {
                13. + lines.len() as f32 * 16.
            };
        if height > 10. {
            c.rect(34., info, 384., height, ink);
        }
        if grid {
            let label = if row.title.is_empty() {
                &row.description
            } else {
                &row.title
            };
            c.text(label, 52., info + 12., 15., 257., WHITE);
            let cost = if row.cost > 0 && row.status != "owned" {
                format!("$ {}", row.cost)
            } else {
                row.status.to_uppercase()
            };
            c.text(&cost, 321., info + 14., 11., 79., accent);
        }
        for (i, s) in lines.iter().enumerate() {
            c.text(
                s,
                52.,
                info + if grid { 40. } else { 11. } + i as f32 * 16.,
                12.,
                348.,
                DIM,
            );
        }
    }
    if adjusting {
        c.rect(34., 454., 384., 80., ink);
        c.text(
            if v.menu == Menu::TattooAdjust {
                "D-pad left / right   Ink color"
            } else {
                "D-pad   Width / Height"
            },
            52.,
            471.,
            13.,
            340.,
            accent,
        );
        c.text(
            "X   Mirror       LT / RT   Opacity",
            52.,
            503.,
            13.,
            340.,
            WHITE,
        );
    }
    if let Some(page) = &package {
        if grid {
            c.text(&format!("$ {}", v.wallet), 52., 608., 12., 204., WHITE);
        }
        page.finish(&mut c);
    }
    if v.graphic_preview.is_some() {
        c.offset = if prefs.right() { 168. + 2. * super::hud_themes::extra(size) } else { 0. };
        c.paint(
            [444., 64., 668., 176.],
            [0., 0., 1., 1.],
            WHITE,
            Some("custom_graphics_slot_preview.texture"),
        );
    }
    c.offset = 0.;
    let extra=super::hud_themes::extra(size);
    // Start a separate batch for the full-width help strip.
    c.out.push(Batch { texture: None, wrapped: false, vertices: Vec::new() });
    c.rect(34., 648., 1212.+2.*extra, 42., ink);
    let mut x = 49.;
    for (key, txt) in [
        ("A", v.help_a.as_str()),
        ("B", &v.help_b),
        (
            "X",
            if v.menu == Menu::TattooSources {
                "Switch layer"
            } else if v.source_filter.is_some() {
                "Collection"
            } else {
                &v.help_x
            },
        ),
        ("Y", &v.help_y),
        ("RB", match v.rows.get(v.selected).and_then(|row| row.favorite) {
            Some(true) => "Unfavorite",
            Some(false) => "Favorite",
            None => "",
        }),
        ("START", &v.help_start),
    ] {
        if txt.is_empty() {
            continue;
        }
        if prefs.menus() {
            c.prompt(key, x, 663., accent);
            x += match key { "START" => 48., "RB" | "LB" => 40., _ => 28. };
        } else {
            x += c.text(key, x, 663., 12., 48., accent) + 7.;
        }
        x += c.text(txt, x, 663., 12., 102., WHITE) + 19.;
    }
    if !adjusting && v.colour_picker.is_none() {
        c.text(
            "LT / RT   Rotate",
            1100.+2.*extra,
            663.,
            12.,
            352.,
            DIM,
        );
    }
    if grid && package.is_none() {
        c.offset = side;
        c.text(&format!("$ {}", v.wallet), 52., 617., 12., 204., WHITE);
    }
}

pub(super) fn map(
    assets: &Assets,
    font: &Font,
    size: (u32, u32),
    out: &mut Vec<Batch>,
    v: skate2_core::ui::city_map::Cursor,
    facts: &super::MapRenderFacts,
    ready: bool,
) {
    use skate2_core::ui::city_map::{IMAGE, SIZE};
    let prefs = skate2_core::hud_theme::current();
    let mut ink = INK;
    let accent = if prefs.menus() { ink[3] = prefs.opacity(); menus::accent() } else { LIME };
    let font = if prefs.menus() { menus::font(assets).unwrap_or(font) } else { font };
    let mut c = Canvas {
        offset: 0.,
        assets,
        font,
        size,
        out,
    };
    if v.classic {
        if prefs.menus() { return; }
        if facts
            .snapshot
            .career
            .as_ref()
            .is_none_or(|s| s.popup.is_none())
        {
            c.rect(40., 34., 188., 36., ink);
            c.text("Y   City survey", 55., 45., 14., 154., accent);
        }
        return;
    }
    c.rect(-1500., -550., 4280., 1850., [0.045, 0.082, 0.116, 1.]);
    let [x, z] = v.at;
    let r = if v.preview.is_some() {
        v.radius.min(54.)
    } else {
        v.radius
    };
    let scale = 360. / r;
    let half = SIZE as f32 / 2.;
    let project = |[a, b]: [f32; 2]| [640. + (a - x) * scale, 360. + (b - z) * scale];
    if ready {
        let [u, w] = project([-half, -half]);
        let [p, q] = project([half, half]);
        c.paint([u, w, p, q], [0., 0., 1., 1.], WHITE, Some(IMAGE));
    }
    let visible = |a: f32, b: f32| (0.0..1280.).contains(&a) && (0.0..720.).contains(&b);
    if v.layer < 2 {
        if v.layer == 0
            && let Some(career) = facts.snapshot.career.as_ref()
        {
            for icon in &career.icons {
                let [a, b] = project(icon.position);
                if visible(a, b) {
                    c.image(&icon.texture, a - 10., b - 10., 20., 20.);
                }
            }
        }
        for point in &facts.locations {
            use skate2_core::ui::map_menu::MapCategory;
            if !matches!(
                point.category,
                MapCategory::Landmarks
                    | MapCategory::Plazas
                    | MapCategory::Skateparks
                    | MapCategory::SpawnPoints
            ) {
                continue;
            }
            let [a, b] = project(point.world_position);
            if visible(a, b) {
                c.rect(a - 4., b - 4., 8., 8., ink);
                c.rect(a - 2., b - 2., 4., 4., WHITE);
            }
        }
    }
    if v.layer == 0 || v.layer == 3 {
        let stops = skate2_core::cut_activities::stops();
        let bits = skate2_core::cut_activities::visited();
        let mut count = 0;
        let mut nearest = (f32::INFINITY, "");
        for stop in stops {
            let [a, b] = project(stop.point);
            let done = bits & stop.bit != 0;
            if done {
                count += 1;
            }
            let d = (x - stop.point[0]).hypot(z - stop.point[1]);
            if d < nearest.0 {
                nearest = (d, stop.title);
            }
            if visible(a, b) {
                c.rect(a - 8., b - 8., 16., 16., ink);
                c.rect(
                    a - 5.,
                    b - 5.,
                    10.,
                    10.,
                    if done { accent } else { [1., 0.54, 0.16, 1.] },
                );
            }
        }
        if v.layer == 3 {
            if prefs.right() { c.offset = 880.; }
            c.rect(30., 148., 340., 111., ink);
            c.text(
                &format!("{} / {}    {}", count, stops.len(), nearest.1),
                48.,
                164.,
                14.,
                307.,
                accent,
            );
            c.text(
                "Open the map within 45 m of each stop",
                48.,
                193.,
                13.,
                305.,
                WHITE,
            );
            c.text(
                if count == stops.len() {
                    "Tour complete"
                } else {
                    "to complete the tour."
                },
                48.,
                216.,
                13.,
                305.,
                WHITE,
            );
        }
    }
    c.offset = 0.;
    let [a, b] = project(v.player);
    if visible(a, b) {
        c.rect(a - 6., b - 6., 12., 12., DARK);
        c.rect(a - 4., b - 4., 8., 8., [0.1, 0.83, 1., 1.]);
    }
    for t in [-20., 7.] {
        c.rect(639. + t, 357., 15., 6., ink);
        c.rect(637., 359. + t, 6., 15., ink);
        c.rect(640. + t, 359., 13., 2., accent);
        c.rect(639., 360. + t, 2., 13., accent);
    }
    if prefs.right() { c.offset = 880.; }
    c.rect(30., 30., 340., 112., ink);
    c.rect(30., 30., 4., 112., accent);
    c.text("NEW SAN VANELONA", 54., 49., 18., 282., WHITE);
    c.text(
        ["All markers", "Locations", "Terrain", "October Tour"][v.layer as usize],
        54.,
        84.,
        13.,
        240.,
        accent,
    );
    c.text(
        &format!(
            "X  {x:.0}     Z  {z:.0}       {:.0} m away",
            (x - v.player[0]).hypot(z - v.player[1])
        ),
        54.,
        112.,
        13.,
        280.,
        DIM,
    );
    c.offset = 0.;
    let m = if r < 120. {
        10.
    } else if r < 550. {
        50.
    } else {
        200.
    };
    if prefs.right() { c.offset = -1030.; }
    c.rect(1060., 30., 190., 65., ink);
    c.rect(1078., 76., m * scale, 2., WHITE);
    c.text(&format!("{m} m"), 1078., 46., 13., 117., WHITE);
    c.text("N", 1215., 46., 14., 22., accent);
    c.offset = 0.;
    c.rect(30., 628., 1220., 62., ink);
    c.text(&format!("A   {}", v.status()), 52., 652., 15., 262., accent);
    c.text(
        if v.preview.is_some() {
            "B   Cancel"
        } else {
            "B   Back"
        },
        340.,
        652.,
        14.,
        120.,
        WHITE,
    );
    c.text(
        "LS   Move      LT / RT   Zoom      R3   Center      X   Layers      Y   Challenges",
        510.,
        652.,
        14.,
        715.,
        WHITE,
    );
}

/// Project a seven-segment LCD through the same FocusLeft transform as
/// mcQuickMenu. Leave room for the LB glyph, label and reception indicator.
pub(super) fn clock(m: super::Matrix, size: (u32,u32), out: &mut Vec<Batch>, hour: f32) {
    const MASK: [u8;10] = [0x3f,0x06,0x5b,0x4f,0x66,0x6d,0x7d,0x07,0x7f,0x6f];
    const BARS: [[f32;4];7] = [
        [1.,0.,9.,2.], [8.,1.,10.,8.], [8.,9.,10.,16.], [1.,15.,9.,17.],
        [0.,9.,2.,16.], [0.,1.,2.,8.], [1.,7.5,9.,9.5],
    ];
    let minutes = (hour.rem_euclid(24.) * 60.) as usize;
    let (hour, period) = skate2_core::hud_theme::current().clock_hour((minutes/60) as u16);
    let digits = [hour as usize/10,hour as usize%10,minutes%60/10,minutes%10];
    let scale = if period.is_some() {0.76} else {1.};
    let col = |v:f32| 366. + scale * (v-366.);
    let mut vertices = Vec::with_capacity(180);
    let mut bar = |x:f32, [l,t,r,b]:[f32;4]| {
        vertices.extend(quad(m,[col(x+l),62.+t,col(x+r),62.+b],[0.;4],[0.012,0.105,0.53,1.],size,false));
    };
    for (digit,x) in digits.into_iter().zip([366.,379.,400.,413.]) {
        for (i,bounds) in BARS.into_iter().enumerate() {
            if MASK[digit] & (1<<i) != 0 {bar(x,bounds);}
        }
    }
    bar(393.,[0.,4.,2.5,6.5]);
    bar(393.,[0.,11.,2.5,13.5]);
    // A compact AM/PM indicator within the original LCD bounds.
    if let Some(period) = period {
        let first = if period == "AM" { [2,5,7,5,5] } else { [6,5,6,4,4] };
        for (origin, width, rows) in [(412.,3,first),(416.,5,[17,27,21,17,17])] {
            for (row,bits) in rows.into_iter().enumerate() {
                for i in 0..width {
                    if bits & (1 << (width-1-i)) == 0 {continue;}
                    let x=origin+i as f32;
                    let y=66.+row as f32*1.7;
                    vertices.extend(quad(m,[x,y,x+1.1,y+1.8],[0.;4],[0.012,0.105,0.53,1.],size,false));
                }
            }
        }
    }
    out.push(Batch{texture:None,wrapped:false,vertices});
}

#[path = "studio_menus.rs"]
pub(super) mod menus;

fn wheel(c: &mut Canvas<'_>, size: (u32,u32), ink: [f32;4], hsv: skate2_core::ui::colour_picker::Hsv) {
        c.rect(94., 118., 252., 252., ink);

        for n in 0..96 {
            let mut tri = Vec::new();
            for i in [None, Some(n), Some(n + 1)] {
                let a = i.unwrap_or(0) as f32 * std::f32::consts::TAU / 96.;
                let uv = if i.is_some() {
                    [a.sin(), -a.cos()]
                } else {
                    [0., 0.]
                };
                let [r, g, b] = hsv.with_cursor(uv).with_slider(1.).display();
                tri.push(super::vertex(
                    IDENTITY,
                    [220. + uv[0] * 125., 244. + uv[1] * 125.],
                    [0.; 2],
                    [r, g, b, 1.],
                    size,
                    true,
                ));
            }
            c.out.last_mut().unwrap().vertices.extend(tri);
        }
        let [x, y] = hsv.cursor();
        c.rect(214. + 125. * x, 238. + 125. * y, 12., 12., DARK);
        c.rect(216. + 125. * x, 240. + 125. * y, 8., 8., WHITE);
        c.bar(64., 407., 266., hsv.slider());
        let [r, g, b] = hsv.display();
        c.rect(352., 391., 40., 32., [r, g, b, 1.]);
}

pub(super) fn name_picker(assets: &Assets, font: &Font, size: (u32,u32), out: &mut Vec<Batch>,
                          bits: [u32;3], nickname: &str) {
    let [hue,saturation,intensity] = bits.map(f32::from_bits);
    let hsv = skate2_core::ui::colour_picker::Hsv { hue, saturation, intensity };
    let mut c = Canvas { offset:0., assets, font, size, out };
    c.rect(0., 0., 1280., 720., [0.,0.,0.,0.68]);
    c.rect(32., 42., 620., 430., [0.035,0.048,0.06,0.99]);
    c.text("Name Color", 64., 66., 26., 500., WHITE);
    wheel(&mut c, size, INK, hsv);
    let [r,g,b] = hsv.display();
    let [red,green,blue] = hsv.display().map(|v| (v*255.).round() as u8);
    c.rect(369., 141., 257., 52., if r+g+b < 1. { WHITE } else { DARK });
    c.text(nickname, 379., 153., 21., 237., [r,g,b,1.]);
    c.text(&format!("RGB   {red}   {green}   {blue}"), 374., 211., 17., 250., WHITE);
    c.text("LS / D-pad   Color", 374., 267., 16., 246., DIM);
    c.text("LT / RT   Brightness", 374., 295., 16., 246., DIM);
    c.text("A   Save      B   Cancel      X   Automatic", 64., 438., 16., 555., WHITE);
}

pub(super) fn preview_controls(assets:&Assets, font:&Font, size:(u32,u32), out:&mut Vec<Batch>) {
    use crate::desktop::{preview, CAMERA, SET, LIGHT, RESET, SHOTS, SETS, LIGHTS};
    let prefs = skate2_core::hud_theme::current();
    let right = prefs.right();
    let mut c = Canvas {offset:0.,assets,font:menus::font(assets).unwrap_or(font),size,out};
    let p = preview();
    let mut x = if right {32.} else {774.};
    for (key,title,action,width) in [
        ("F1  CAMERA", SHOTS[p.shot], CAMERA, 118.),
        ("F2  SCENE", SETS[p.background], SET, 118.),
        ("F3  LIGHT", LIGHTS[p.light], LIGHT, 118.),
        ("HOME", "Reset", RESET, 95.),
    ] {
        c.rect(x,22.,width,51.,[0.012,0.018,0.025,0.92]);
        c.rect(x,22.,width,2.,menus::accent());
        c.text(key,x+9.,31.,10.,width-18.,menus::accent());
        c.text(title,x+9.,48.,14.,width-18.,WHITE);
        c.hit(x,22.,width,51.,usize::MAX,action);
        x+=width+5.;
    }
}
