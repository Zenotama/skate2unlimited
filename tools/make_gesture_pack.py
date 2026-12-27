"""Build the original Unlimited gesture pack in an empty Blender scene.

blender --background --factory-startup --python tools/make_gesture_pack.py -- OUTPUT
The rig is an original upper-body study in metres. It has no game data.
"""
from pathlib import Path
import sys
import math
import bpy
from mathutils import Matrix, Quaternion, Vector as V

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from unlimited_gesture import bake

# Positions are written for the left hand. Mirror them for the right.
# x out, y up, z forward. Palm angles can change independently of the elbow.
U, D, F, B, X, I = (0,1,0), (0,-1,0), (0,0,1), (0,0,-1), (1,0,0), (-1,0,0)
grips = {
    "loose": (.22,.22,.32,.39,.46),
    "open": (.08,.04,.07,.09,.12),
    "fist": (.96,1.,1.,1.,1.),
    "middle": (.91,.99,0.,1.,1.),
    "point": (.78,.02,.98,1.,1.),
    "frame": (.0,.0,.94,.97,.98),
    "hook": (.6,.58,.59,.60,.61),
    "pinch": (.76,.48,.37,.3,.24),
    "grip": (.52,.72,.84,.92,.97),
}

def hand(x,y,z,direction=D,palm=I,shape="loose",flare=0):
    return V((x,y,z))*.01, V(direction), V(palm), V(grips[shape][:3]), V(grips[shape][3:]), flare

rest = hand(26,93,6,(0,-1,.18),(-1,-.15,.14))
def cue(start, left=rest, right=None, pitch=0, yaw=0, tilt=0, nod=0, look=0, cock=0):
    return start, (left,right or left), (pitch,yaw,tilt,nod,look,cock)

def weep(h,x,z=23):
    return hand(x,h,z,(-.24,.65,-.75),I,"fist",.45)

def choke(y,x=14):
    return hand(x,y,15,(-1,.22,-.43),(-.4,0,-1),"hook",.6)

def palms(x,y,z):
    return hand(x,y,z,(-.25,.45,1),U,"open",.45)

def salute(h,x=24):
    return hand(x,h,32,(.05,1,.04),B,"middle")

def clap(x,y,z,angle):
    return hand(x,y,z,(-angle,.42,1),(-1,.1,-.24),"open",.08)

def point(x,y,z,direction):
    return hand(x,y,z,direction,(-.9,-.34,0),"point",.23)

def frame(x,y,flip):
    # Opposite corners of a viewfinder, thumbs pointing in.
    return hand(x,y,32,U if flip else (-1,.04,.02),F,"frame",.28 if flip else .83)

def wallet(x,y,z):
    return hand(x,y,z,(-1,.18,.6),U,"hook",.22)

def cash(x,y,z):
    return hand(x,y,z,(-.85,.15,.72),D,"pinch",.32)

def pad(x,y,z):
    return hand(x,y,z,(-.46,.1,.92),(-.9,.3,-.1),"grip",.03)

def tug(x,y,z):
    return hand(x,y,z,(.2,-.85,-.5),(-.6,.4,-1),"grip",.66)

def routines():
    # Times in 60 Hz samples. Cone of attention follows the working hand.
    yield "cry_about_it", [
        cue(0),cue(17,weep(128,22,30),pitch=5,nod=14),
        cue(29,weep(156,11),pitch=8,nod=9,cock=5),
        cue(36,weep(154,15),pitch=10,nod=13,cock=-4),
        cue(45,weep(156,10),pitch=7,nod=8,cock=-5),
        cue(54,weep(153,16),pitch=10,nod=15,cock=4),
        cue(64,weep(156,10),pitch=7,nod=8,cock=5),
        cue(74,weep(153,16),pitch=10,nod=12,cock=-4),
        cue(85,weep(156,11),pitch=6,nod=10),
        cue(99,palms(41,137,29),pitch=-7,nod=-14),
        cue(111,palms(39,126,27),pitch=6,nod=10),
        cue(121,palms(40,132,29),pitch=-4,nod=-10),
        cue(132,palms(37,120,25),pitch=5,nod=6), cue(154)]
    yield "choke_artist", [
        cue(0),cue(14,rest,choke(136,21),nod=8),cue(26,choke(143),choke(151,13),nod=-11),
        cue(40,choke(146),choke(152),pitch=-9,nod=-20,cock=8),
        cue(54,choke(144),choke(150),pitch=11,tilt=8,nod=10,cock=-10),
        cue(70,choke(145),choke(151),pitch=-5,tilt=-7,nod=-16,cock=-8),
        cue(84,choke(144),choke(150),pitch=14,tilt=-6,nod=13,cock=6),
        cue(103,choke(143),choke(150),pitch=22,tilt=7,nod=19,cock=9),
        cue(119,rest,choke(138,16),pitch=15,nod=15),cue(145)]
    yield "double_bird", [
        cue(0),cue(15,hand(30,102,23,F,I,"fist"),pitch=5,nod=7),
        cue(32,hand(24,135,34,U,B,"fist"),pitch=-2,nod=2),
        cue(44,salute(151),pitch=-6,nod=-3),
        cue(64,salute(154,30),pitch=-10,nod=3,look=8,cock=7),
        cue(81,salute(149,26),pitch=-7,nod=0,look=-6,cock=-5),
        cue(101,salute(152,27),pitch=-9,nod=6),
        cue(115,hand(28,125,34,U,B,"fist"),pitch=-2),cue(139)]
    claps = [cue(0),cue(22,clap(38,134,27,.75),nod=-4,cock=8)]
    for i in range(3):
        t=37+i*47
        claps.extend([cue(t,clap(2.8,137,34,.015),clap(2.8,133,35,.015),pitch=2,nod=7,cock=6),
                      cue(t+4,clap(2.8,137,34,.015),clap(2.8,133,35,.015),pitch=2,nod=6,cock=6),
                      cue(t+29,clap(34,135,30,.7),pitch=-2,nod=-6,look=5-i*4,cock=6)])
    yield "slow_clap",claps+[cue(184)]
    yield "count_it", [
        cue(0),cue(16,palms(31,120,28),point(23,131,30,F),nod=16),
        cue(25,palms(37,115,32),point(16,103,34,(0,-1,.5)),pitch=12,nod=21,look=-12),
        cue(37,palms(34,119,28),point(21,125,32,(0,-1,.7)),pitch=6,nod=9),
        cue(45,palms(38,116,32),point(16,102,33,(0,-1,.4)),pitch=11,nod=18),
        cue(62,palms(42,135,30),pitch=-4,nod=-8,cock=11),
        cue(80,palms(45,142,31),pitch=-6,nod=4,look=20),
        cue(97,palms(46,131,29),nod=-3,look=-20),
        cue(113,rest,point(21,143,46,F),pitch=6,nod=3),cue(140)]
    yield "film_this", [
        cue(0),cue(18,frame(24,129,True),frame(26,148,False),nod=7),
        cue(34,frame(11,153,True),frame(11,168,False),pitch=3,nod=-3,cock=5),
        cue(56,frame(10,154,True),frame(10,167,False),yaw=12,look=-4,cock=6),
        cue(94,frame(11,155,True),frame(11,168,False),yaw=-13,look=5,cock=-5),
        cue(113,frame(13,152,True),frame(13,170,False),yaw=1,look=0),
        cue(127,frame(27,136,True),frame(30,148,False),nod=5),cue(149)]
    cover=hand(11,157,19,(-1,.15,-.2),B,"loose",.4)
    yield "that_was_filthy", [
        cue(0),cue(11,palms(36,119,24),cover,pitch=-8,nod=-9,cock=-7),
        cue(23,palms(53,132,15),cover,pitch=-13,tilt=-8,nod=3),
        cue(41,point(18,144,47,F),cover,pitch=2,tilt=-4,nod=4),
        cue(55,point(21,137,38,F),cover,pitch=8,nod=8,look=14),
        cue(66,point(19,143,47,F),cover,pitch=3,nod=-4,look=-12),
        cue(91,palms(42,127,28),cover,pitch=-7,nod=0,look=8,cock=-7),
        cue(111,palms(37,123,26),palms(27,124,33),nod=-5),cue(137)]
    bills=[cue(0),cue(19,wallet(14,128,28),cash(18,141,29),nod=21)]
    for i in range(3):
        t=26+22*i
        bills.extend([cue(t,wallet(10,129,30),cash(5,135,32),pitch=4,nod=20),
                      cue(t+13,wallet(13,131,29),cash(27,142,33),nod=13,look=-8)])
    yield "bankroll",bills+[cue(93,wallet(9,127,30),cash(4,135,31),pitch=6,nod=16),
        cue(107,palms(41,157,31),hand(28,183,27,U,F,"open",.47),pitch=-9,nod=-20),
        cue(134,palms(50,133,21),palms(50,151,26),pitch=-6,nod=-12),cue(161)]
    tpose=hand(73,143,-4,X,D,"open")
    yield "disconnected",[cue(0),cue(11),cue(15,tpose),cue(125,tpose),cue(130),cue(148)]
    lag=[cue(0)]
    for t in [13,41,69]:
        lag.extend([cue(t,point(31,126,34,F),palms(32,111,24),yaw=13,nod=7),
                    cue(t+11,hand(28,169,29,U,F,"open"),point(25,108,30,D),yaw=-17,tilt=7,cock=-11),
                    cue(t+19,hand(28,169,29,U,F,"open"),point(25,108,30,D),yaw=-17,tilt=7,cock=-11),
                    cue(t+24,point(31,126,34,F),palms(32,111,24),yaw=13,nod=7)])
    yield "lag_spike",lag+[cue(112,palms(36,128,28),nod=-4,cock=12),cue(137)]
    yield "pants_check",[cue(0),cue(18,rest,nod=29,look=12),cue(29,tug(18,101,11),pitch=9,nod=25),
        cue(40,tug(16,103,9),pitch=13,nod=24),cue(49,tug(17,111,12),pitch=5,nod=20),
        cue(61,tug(16,103,10),pitch=10,nod=21),cue(70,tug(17,112,10),pitch=4,nod=17),
        cue(89,tug(16,106,9),nod=5,look=-35),cue(110,tug(17,104,11),look=38,cock=6),cue(136)]
    yield "rage_quit",[cue(0),cue(18,pad(10,121,32),pitch=7,nod=20),
        cue(28,pad(11,128,33),pad(11,123,31),pitch=5,tilt=4,nod=10),
        cue(39,pad(11,120,31),pad(11,128,32),pitch=9,tilt=-4,nod=18),
        cue(50,pad(11,141,35),pitch=-3,nod=11),cue(69,pad(11,183,23),pitch=-13,nod=-16),
        cue(79,hand(16,109,34,(0,-1,.5),I,"open",.35),pitch=27,nod=20),
        cue(92,hand(24,104,27,D,I,"open"),pitch=26,nod=18),
        cue(109,palms(45,146,29),pitch=-7,nod=-12),cue(128,palms(48,133,21),yaw=28,nod=6),
        cue(145,rest,yaw=-23,nod=8,look=-15),cue(167)]

# The arm chains use the same reference directions as the generic exporter.
upper = V((.1925,-.2247,.0293))
lower = V((.1406,-.1637,.1111))
finger = V((.081,-.037,.033))
thumb = V((0.,-.011,.039))
identity = Quaternion()
space = Quaternion(X, math.pi/2)

def orient(forward, side):
    f = forward.normalized()
    h = f.cross(side).normalized()
    return Matrix((f,h.cross(f),h)).transposed().to_quaternion()

def mirrored(q,sign):
    return Quaternion((q.w, q.x, q.y*sign, q.z*sign))

def palm_rotation(f,palm):
    return orient(f,palm) @ orient(finger,finger.cross(thumb)).inverted()

def elbow_pose(position, flare):
    target = position - V((.18,1.43,-.041))
    aim = target.normalized()
    r = min(upper.length + lower.length - .0001, max(.09,target.length))
    along = .5*(r+(upper.length_squared-lower.length_squared)/r)
    pole = V((.48+flare,-.9,-.64))
    bend = (pole-aim*pole.dot(aim)).normalized()
    elbow = aim*along + bend*math.sqrt(max(upper.length_squared-along**2,0))
    fore = aim*r-elbow
    # Maintain an anatomical hinge and distribute wrist twist down the forearm.
    u = orient(elbow,fore) @ orient(upper,lower).inverted()
    v = orient(fore,-elbow) @ orient(lower,-upper).inverted()
    return u, v

def arm(left, right, t, sign, output):
    start, _, _, a, b, flare = left
    goal, _, _, a1, b1, flare1 = right
    u, v = elbow_pose(start.lerp(goal,t), flare+(flare1-flare)*t)
    # Work out forearm pronation and hand flexion at the keys. Blending the
    # local joint angles avoids flipping at the palm's +/-180 degree seam.
    def articulation(key):
        pos, direction, palm, _, _, flare = key
        _, fore_q = elbow_pose(pos, flare)
        relative = fore_q.inverted() @ palm_rotation(direction, palm)
        axis = lower.normalized()
        z = V((relative.x, relative.y, relative.z)).dot(axis)
        angle = (2*math.atan2(z, relative.w) + math.pi) % math.tau - math.pi
        if angle > math.radians(148):
            angle -= math.tau
        swing = relative @ Quaternion(axis, -angle)
        if swing.w < 0:
            swing.negate()
        # Keep the soft tissue at the wrist from collapsing. Most of the
        # palm turn belongs along the forearm. The remainder is a modest
        # wrist rotation and a separate bend towards the back of the hand.
        roll = max(-1.68, min(1.55, angle*.76))
        bend = min(1.18, swing.angle)
        residual = max(-.56, min(.55, angle-roll))
        wrist = Quaternion(axis,-roll) @ Quaternion(swing.axis,bend) @ Quaternion(axis,roll+residual)
        return roll, wrist

    r0, w0 = articulation(left)
    r1, w1 = articulation(right)
    roll = r0 + (r1-r0)*t
    v = v @ Quaternion(lower.normalized(), roll)
    wrist = w0.slerp(w1,t)
    side = "Left" if sign>0 else "Right"
    def setq(name,q):
        output[side+name] = mirrored(q,sign)
    setq("Shoulder",identity)
    setq("Arm",u)
    setq("ForeArm",u.inverted()@v)
    setq("Hand",wrist)
    curl = finger.cross(finger.cross(thumb)).normalized()
    for i,(name,amount) in enumerate(zip(("Thumb","Index","Middle","Ring","Pinky"),
                                         (*a.lerp(a1,t),*b.lerp(b1,t)))):
        angles = (40,30,24) if i==0 else (63,82,48)
        axis = thumb.cross(finger).normalized() if i==0 else curl
        for j,degrees in enumerate(angles):
            q = Quaternion(axis, math.radians(degrees*amount))
            if i==0 and j==0:
                q = Quaternion(finger.normalized(),math.radians(-33*amount)) @ q
            setq("Hand"+name+str(j+1),q)

def solve(before,after,time):
    f0,hands,body=before
    f1,ends,finish=after
    t=(time-f0)/(f1-f0)
    t=t*t*(3-2*t)
    out={}
    pitch,yaw,tilt,nod,look,cock=[math.radians(x+(y-x)*t) for x,y in zip(body,finish)]
    for name,k in zip(("Spine","Spine1","Spine2","Spine3"),(.18,.23,.28,.31)):
        out[name]=Quaternion(U,yaw*k)@Quaternion(X,pitch*k)@Quaternion(F,tilt*k)
    for name,k in zip(("Neck","Neck1","Head"),(.2,.3,.5)):
        out[name]=Quaternion(U,look*k)@Quaternion(X,nod*k)@Quaternion(F,cock*k)
    for i,sign in enumerate([1,-1]):
        arm(hands[i],ends[i],t,sign,out)
    return out

def rig():
    data=bpy.data.armatures.new("Gesture study")
    obj=bpy.data.objects.new("Unlimited",data)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.objects.active=obj
    obj.select_set(True)
    bpy.ops.object.mode_set(mode='EDIT')
    def joint(name,parent,start,end):
        bone=data.edit_bones.new(name)
        bone.head=space@V(start)
        bone.tail=space@V(end)
        if parent: bone.parent=data.edit_bones[parent]
        return name
    parent=None
    y=1.01
    for name,h in zip(("Spine","Spine1","Spine2","Spine3","Neck","Neck1","Head"),
                      (.10,.11,.13,.14,.05,.05,.19)):
        parent=joint(name,parent,(0,y,0),(0,y+h,0))
        y+=h
    for side,sign in [("Left",1),("Right",-1)]:
        def mirror(p):
            return V((p[0]*sign,p[1],p[2]))
        a=V((.18,1.43,-.041))
        b=a+upper
        w=b+lower
        last="Spine3"
        for part,start,end in [("Shoulder",(.03,1.46,0),a),("Arm",a,b),("ForeArm",b,w),("Hand",w,w+finger)]:
            last=joint(side+part,last,mirror(start),mirror(end))
        for i,digit in enumerate(("Thumb","Index","Middle","Ring","Pinky")):
            p=w+(thumb if not i else finger+V((0,0,(2-i)*.021)))
            delta=V((.016,-.012,.027)) if not i else finger.normalized()*.03
            parent=last
            for j in range(3):
                parent=joint(last+digit+str(j+1),parent,mirror(p),mirror(p+delta))
                p+=delta
                delta*=.8
    bpy.ops.object.mode_set(mode='OBJECT')
    obj.animation_data_create()
    data.display_type="STICK"
    return obj

def main(directory):
    directory.mkdir(parents=True,exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene=bpy.context.scene
    scene.render.fps=60
    scene.frame_start=1
    obj=rig()
    # Convert model-space swings to bone-local rotations on the editable rig.
    axes={p.name:p.bone.matrix_local.to_quaternion().inverted()@space for p in obj.pose.bones}
    for name,keys in routines():
        action=bpy.data.actions.new(name)
        action.use_fake_user=True
        obj.animation_data.action=action
        scene.frame_end=keys[-1][0]+1
        prev={}
        for time in range(scene.frame_end):
            i=next(i for i,k in enumerate(keys[1:]) if k[0]>=time)
            for bone,q in solve(keys[i],keys[i+1],time).items():
                p=obj.pose.bones[bone]
                q=axes[bone]@q@axes[bone].inverted()
                if bone in prev and prev[bone].dot(q)<0: q.negate()
                prev[bone]=q
                p.rotation_quaternion=q
                p.keyframe_insert(data_path="rotation_quaternion",frame=time+1)
        scene.frame_set(1)
        data=bake(scene,obj,1,scene.frame_end)
        assert data[4]==45
        (directory/(name+".s2g")).write_bytes(data)
        print("BAKED",name,scene.frame_end,len(data),flush=True)
    obj.animation_data.action=bpy.data.actions["double_bird"]
    scene.frame_end=int(obj.animation_data.action.frame_range[1])
    scene.frame_set(64)
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type == "VIEW_3D":
                view=area.spaces.active.region_3d
                view.view_distance=2.3
                view.view_location=(0,0,1.37)
                view.view_perspective="ORTHO"
                view.view_rotation=space
    bpy.ops.object.mode_set(mode="POSE")
    bpy.ops.pose.select_all(action="DESELECT")
    obj.data.bones.active=obj.data.bones["RightHand"]
    bpy.ops.wm.save_as_mainfile(filepath=str(directory/"Unlimited.blend"),compress=True)

if __name__=="__main__":
    main(Path(sys.argv[sys.argv.index("--")+1]).resolve())
