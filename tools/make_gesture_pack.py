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
    "approve": (0.,.96,1.,1.,1.),
    "blade": (.09,.01,.018,.022,.03),
    "loose": (.22,.22,.32,.39,.46),
    "open": (.08,.04,.07,.09,.12),
    "fist": (.96,1.,1.,1.,1.),
    "middle": (.91,.99,0.,1.,1.),
    "point": (.78,.02,.98,1.,1.),
    "frame": (.0,.0,.94,.97,.98),
    "hook": (.6,.58,.59,.60,.61),
    "pinch": (.79,.56,.38,.3,.26),
    "fan": (.19,.0,.04,.14,.23),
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
    return hand(x,h,32,((x-25)*.018,1,(h-153)*.022),B,"middle")

def clap(x,y,z,angle):
    return hand(x,y,z,(-angle,.42,1),(-1,.0,-.03),"open",.08)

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
        cue(0),cue(17,weep(128,22,30),weep(112,27,26),pitch=5,yaw=-4,nod=14),
        cue(29,weep(156,11),pitch=8,nod=9,cock=5),
        cue(36,weep(154,15),weep(157,11,21),pitch=10,nod=13,cock=-4),
        cue(45,weep(156,10),pitch=7,nod=8,cock=-5),
        cue(54,weep(153,16),pitch=10,nod=15,cock=4),
        cue(64,weep(156,10),weep(152,15,22),pitch=7,nod=8,cock=5),
        cue(74,weep(153,16),pitch=10,nod=12,cock=-4),
        cue(85,weep(156,11),pitch=6,nod=10),
        cue(99,palms(41,137,29),palms(48,129,27),pitch=-7,yaw=8,nod=-14),
        cue(111,palms(39,126,27),palms(39,137,23),pitch=6,yaw=-5,nod=10),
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
        cue(0), cue(10,hand(23,96,9),hand(31,96,14),pitch=6,yaw=-8,nod=9,look=8),
        cue(21,hand(34,107,25,F,I,"grip"),hand(26,120,33,(0,.5,1),I,"fist"),
            pitch=9,yaw=4,tilt=-4,nod=11,look=-6),
        cue(30,hand(24,129,36,U,B,"fist"),hand(21,142,39,U,B,"fist"),
            pitch=1,yaw=9,tilt=-4,nod=1,look=-9),
        cue(40,salute(153,24),salute(159,23),pitch=-9,yaw=5,tilt=-5,nod=-5,look=-6),
        cue(48,salute(149,25),salute(151,27),pitch=-6,tilt=-2,nod=6,cock=4),
        cue(66,salute(157,32),salute(146,23),pitch=-10,yaw=-9,tilt=4,nod=4,look=19,cock=5),
        cue(78,salute(146,31),salute(152,20),pitch=-6,yaw=-2,nod=9,look=-4,cock=-3),
        cue(91,salute(149,23),salute(159,34),pitch=-9,yaw=11,tilt=-5,nod=5,look=-21,cock=-6),
        cue(104,salute(145,27),salute(150,28),pitch=-3,yaw=5,nod=4,look=-4),
        cue(116,hand(32,112,27,F,I,"loose"),hand(32,137,35,U,B,"fist"),pitch=4,tilt=4,nod=6),
        cue(129,hand(28,95,1),hand(31,101,21),yaw=-4,nod=1),cue(144)]
    # One hand is the target, the other strikes and rebounds. Bias contact
    # across the centre line. Fingers stay extended through the impact.
    claps = [cue(0),cue(11,hand(20,104,19),hand(31,97,11),pitch=4,yaw=-5,nod=7),
             cue(24,clap(17,139,32,.18),clap(43,131,24,.9),yaw=-11,nod=-5,cock=7)]
    for i,(t,h,z,x) in enumerate([(39,135,35,5),(83,139,34,1),(125,132,36,-4)]):
        def hit():
            return clap(2.55+x,h+2,z,.0),clap(2.55-x,h-2,z+1,.0)
        claps.extend([
            cue(t-6,clap(9+x,h+3,z-1,.1),clap(25-x,h-4,z-2,.44),pitch=-2,yaw=-6,nod=-3,cock=6),
            cue(t,*hit(),pitch=2,yaw=1,nod=5,cock=6),
            cue(t+2,*hit(),pitch=3,yaw=3,nod=7,cock=6),
            cue(t+9,clap(10+x,h+2,z,.12),clap(19-x,h-4,z-1,.25),pitch=1,yaw=4,nod=9,cock=4),
            cue(t+24,clap(19+x,h+4,z-4,.27),clap(40-x,h-2,z-7,.83),
                pitch=-4,yaw=-10,tilt=i*3-3,nod=-7,look=11-i*7,cock=5)])
    yield "slow_clap",claps+[cue(164,hand(31,110,25),hand(37,102,12),pitch=4,nod=4),cue(183)]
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
        cue(0),cue(17,palms(36,119,24),cover,pitch=-8,nod=-9,cock=-7),
        cue(28,palms(53,132,15),cover,pitch=-13,tilt=-8,nod=3),
        cue(41,point(18,144,47,F),cover,pitch=2,tilt=-4,nod=4),
        cue(55,point(21,137,38,F),cover,pitch=8,nod=8,look=14),
        cue(66,point(19,143,47,F),cover,pitch=3,nod=-4,look=-12),
        cue(91,palms(42,127,28),cover,pitch=-7,nod=0,look=8,cock=-7),
        cue(111,palms(37,123,26),palms(27,124,33),nod=-5),cue(137)]
    bills=[cue(0),cue(11,hand(22,107,19),hand(31,98,9),yaw=-8,nod=13),
           cue(21,wallet(14,128,28),cash(20,143,29),yaw=-7,nod=21,look=8)]
    for i,t in enumerate((28,50,70)):
        bills.extend([cue(t,wallet(11,127,30),cash(6,136,30),pitch=4,yaw=4,nod=18),
                      cue(t+5,wallet(10,125,31),hand(3,132,31,(-1,0,.27),D,"pinch",.38),
                          pitch=6,yaw=5,nod=20),
                      cue(t+13,wallet(15,128,29),hand(27+i*2,142+i*2,34,(-.5,.4,1),D,"fan",.37),
                          yaw=-9,tilt=3,nod=10,look=-12)])
    yield "bankroll",bills+[cue(94,wallet(10,126,30),cash(6,135,31),pitch=9,nod=19,yaw=7),
        cue(100,wallet(13,132,32),hand(8,145,37,U,I,"grip"),pitch=4,nod=2),
        cue(111,palms(42,149,26),hand(28,181,26,U,F,"fan",.47),pitch=-10,nod=-17,yaw=13,look=-16),
        cue(121,palms(52,142,24),hand(46,164,27,(.3,1,.4),F,"open",.4),pitch=-8,nod=-13,look=13),
        cue(137,palms(46,127,24),palms(53,137,23),pitch=-3,nod=-5,look=19),
        cue(151,hand(25,94,3),hand(33,105,15),pitch=3,nod=5),cue(165)]
    tpose=hand(73,143,-4,X,D,"open")
    yield "disconnected",[cue(0),cue(11),cue(18,tpose),cue(125,tpose),cue(133),cue(148)]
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
        cue(50,pad(11,141,35),pitch=-3,nod=11),cue(66,pad(11,183,23),pitch=-13,nod=-16),
        cue(81,hand(16,109,34,(0,-1,.5),I,"open",.35),pitch=27,nod=20),
        cue(92,hand(24,104,27,D,I,"open"),pitch=26,nod=18),
        cue(109,palms(45,146,29),palms(51,130,23),pitch=-7,yaw=-9,nod=-12),cue(128,palms(48,133,21),palms(37,148,25),yaw=23,nod=6),
        cue(145,rest,yaw=-23,nod=8,look=-15),cue(167)]

    yield from social_actions()

def social_actions():
    """Original performances. Hand positions use the same body-relative space."""
    def approve(x,y,z):
        return hand(x,y,z,(-.08,.04,1),I,"approve",.12)

    # A low wind-up, a jab out front, then a smaller nod of approval.
    yield "thumbs_up", [
        cue(0),cue(12,rest,hand(32,101,14,F,I,"loose"),yaw=-7,nod=4,look=13),
        cue(26,hand(30,95,1),hand(24,126,26,F,I,"grip"),pitch=5,yaw=-12,nod=12),
        cue(38,hand(25,94,-4),approve(17,142,46),pitch=3,yaw=10,nod=-9,look=-6),
        cue(48,hand(22,96,4),approve(19,138,42),pitch=7,yaw=12,nod=10),
        cue(61,rest,approve(23,146,44),pitch=-2,yaw=8,nod=-6,cock=5),
        cue(82,rest,approve(18,140,41),pitch=2,yaw=3,nod=4,cock=-3),
        cue(97,hand(26,94,19),hand(26,117,29,F,I,"loose"),pitch=-2,yaw=-7,look=8),
        cue(111,rest,hand(31,95,4),yaw=-4),cue(126)]

    # Find the brow with the index finger. Release in a sweeping arc.
    hip=hand(20,110,8,(-.25,-.95,.18),I,"loose",.85)
    def brim(x,y,z):
        return hand(x,y,z,(-1,.31,-.24),(.04,-1,.45),"blade",1.5)
    yield "salute", [
        cue(0),cue(13,hip,hand(34,104,14),pitch=4,yaw=-6,nod=6),
        cue(27,hip,hand(39,145,25,(-.6,.8,.13),F,"blade",.9),pitch=-3,yaw=5,look=-9),
        cue(38,hip,brim(23,161,13),pitch=-4,yaw=3,nod=-3,cock=3),
        cue(47,hip,brim(24,158,14),pitch=2,yaw=4,nod=6),
        cue(61,hip,brim(23,161,13),pitch=-2,yaw=3,nod=-1),
        cue(77,hip,brim(25,161,15),pitch=-3,yaw=1,look=-6),
        cue(90,hip,hand(48,166,22,(.68,.59,.44),F,"blade",.55),yaw=9,tilt=-3,nod=1),
        cue(102,hip,hand(62,141,15,(.88,-.3,.42),D,"open",.35),pitch=4,yaw=15,nod=4),
        cue(118,hand(24,98,11),hand(42,103,5),yaw=6,nod=2),cue(138)]

    # Solo chest bump. A double tap over the heart sets up the pop.
    def tap(x,y,z):
        return hand(x,y,z,(-.93,.29,-.22),B,"fist",.8)
    def cocked(x,y,z):
        return hand(x,y,z,(.03,.56,.86),I,"fist",.51)
    yield "chest_bump", [
        cue(0),cue(13,hand(34,99,14),cocked(25,120,25),pitch=6,yaw=-8,nod=9),
        cue(25,cocked(32,110,20),tap(2,135,18),pitch=1,yaw=10,nod=5),
        cue(33,cocked(36,116,20),tap(13,137,28),yaw=-5,nod=-2),
        cue(42,cocked(35,110,24),tap(1,136,18),pitch=4,yaw=11,nod=12),
        cue(57,cocked(24,117,33),cocked(26,120,32),pitch=18,yaw=4,nod=12),
        cue(72,cocked(48,126,6),cocked(45,130,5),pitch=-13,yaw=-7,nod=-11,tilt=-4),
        cue(82,cocked(44,122,11),cocked(42,126,10),pitch=-6,yaw=-2,nod=3),
        cue(99,cocked(43,115,13),cocked(39,118,12),pitch=-7,yaw=10,look=-19,nod=1),
        cue(115,hand(33,98,7),hand(31,103,12),pitch=4,yaw=6,nod=6),cue(137)]

    # Theater bow with a palm-up invitation and the other arm swept behind.
    sash=hand(7,121,20,(-1,-.10,-.14),B,"blade",.9)
    back=hand(25,103,-21,(.04,-.97,-.2),I,"loose",.96)
    yield "take_a_bow", [
        cue(0),cue(18,palms(37,117,22),palms(38,121,26),pitch=-5,yaw=-9,nod=-6),
        cue(34,palms(58,140,17),palms(54,143,23),pitch=-7,yaw=8,nod=-2,look=15),
        cue(52,hand(38,119,-5,flare=.85),palms(28,128,32),yaw=14,look=-7),
        cue(68,back,sash,pitch=21,yaw=4,nod=9),
        cue(87,back,sash,pitch=49,yaw=-5,nod=14,tilt=4),
        cue(103,back,sash,pitch=46,yaw=-4,nod=15,tilt=4),
        cue(116,back,sash,pitch=32,yaw=2,nod=-11,look=9,cock=4),
        cue(137,hand(32,100,-10),palms(28,126,30),pitch=-4,yaw=7,nod=-4),
        cue(149,rest,hand(36,109,18),yaw=2,nod=5),cue(168)]
    # Check the time on an imaginary watch, then spring one finger up.
    watch=hand(11,123,29,(-.95,.12,.29),D,"fist",.72)
    yield "middle_finger", [
        cue(0),cue(16,hand(24,107,24,F,I),rest,pitch=6,yaw=8,nod=18),
        cue(30,watch,point(17,132,32,(-.85,-.43,.3)),pitch=10,yaw=-6,nod=20),
        cue(43,watch,point(11,128,32,(-1,-.41,.12)),pitch=8,yaw=-7,nod=19),
        cue(55,watch,hand(20,131,28,U,B,"fist"),pitch=1,nod=-6,look=6),
        cue(69,hand(26,103,14),salute(156,14),pitch=-5,yaw=14,tilt=-6,nod=2,look=-10),
        cue(78,rest,salute(149,16),pitch=1,yaw=8,nod=6,look=-8),
        cue(99,hip,salute(153,18),pitch=-3,yaw=6,nod=1,look=-6,cock=8),
        cue(113,hip,salute(149,15),pitch=-2,yaw=-4,nod=-2,cock=-4),
        cue(125,hand(23,97,9),hand(25,130,26,U,B,"fist"),pitch=4,yaw=-9,nod=3),
        cue(142,rest,hand(33,98,4),yaw=-3),cue(154)]

    # Point, fold over in two uneven laughs, catch a breath, point again.
    ribs=hand(11,117,19,(-.9,.19,-.26),B,"loose",.88)
    yield "ha_ha", [
        cue(0),cue(14,hand(31,107,21),point(25,120,28,F),pitch=-6,nod=-9),
        cue(27,palms(39,131,28),point(14,145,46,F),pitch=4,yaw=14,nod=-5,look=-9),
        cue(40,ribs,point(21,135,41,F),pitch=12,yaw=8,tilt=7,nod=9),
        cue(50,ribs,point(23,128,38,F),pitch=26,yaw=3,tilt=9,nod=18),
        cue(61,ribs,point(25,137,42,F),pitch=10,yaw=6,nod=-8),
        cue(73,ribs,hand(23,124,33,F,I),pitch=30,yaw=-6,nod=14,tilt=8),
        cue(93,ribs,palms(31,136,29),pitch=-9,yaw=-7,nod=-19,cock=-8),
        cue(108,ribs,point(19,142,45,F),pitch=8,yaw=14,nod=5,look=-10),
        cue(128,hand(18,114,15),hand(34,116,18),pitch=4,yaw=3,nod=5),
        cue(146)]

    # A single flat-hand warning in front of the collar, followed by a shake.
    def cut(x,h,z):
        return hand(x,h,z,(-1,.03,-.07),D,"blade",1.12)
    yield "neck_slice", [
        cue(0),cue(14,hip,hand(31,106,21,F,I),pitch=2,yaw=-8,look=12),
        cue(31,hip,cut(8,137,28),pitch=-1,yaw=6,nod=-7),
        cue(45,hip,cut(-10,149,18),pitch=-4,yaw=14,nod=-6,look=-15),
        cue(58,hip,cut(-9,148,18),yaw=12,nod=-9,look=-10),
        cue(70,hip,cut(12,148,18),pitch=1,yaw=2,nod=-6,look=2),
        cue(82,hip,cut(35,148,22),pitch=-1,yaw=-12,nod=-8,look=9),
        cue(94,hip,hand(39,137,25,(-.8,-.27,.58),D,"blade",.65),yaw=-9,nod=6,look=-14),
        cue(109,hip,hand(28,112,26,F,I),pitch=4,yaw=-3,look=16,cock=4),
        cue(122,rest,hand(31,97,8),look=-9),cue(139)]

    # Circle the index beside the temple, then open the question to the crowd.
    def temple(angle):
        dx,dy=math.cos(angle),math.sin(angle)
        return hand(21+3*dx,151+3*dy,18,(-.27+.34*dx,1+.2*dy,-.16),I,"point",.76)
    puzzlement=[cue(0),cue(17,hip,point(27,114,27,F),yaw=9,nod=6,look=-15),
                cue(31,hip,temple(0),tilt=-5,nod=-2,cock=5)]
    for i in range(1,9):
        a=i*math.pi/2
        puzzlement.append(cue(31+i*7,hip if i<4 else palms(40,123,26),temple(a),
                              yaw=4*math.sin(a),tilt=-4,nod=3*math.cos(a),cock=7-i))
    yield "you_crazy",puzzlement+[
        cue(101,palms(49,135,28),palms(41,143,31),pitch=-7,yaw=9,nod=6,look=-10,cock=-7),
        cue(119,palms(41,130,29),palms(47,123,24),yaw=-14,nod=1,look=18,cock=5),
        cue(136,hand(32,104,16),hand(29,99,11),pitch=5,nod=4),cue(150)]

# The arm chains use the same reference directions as the generic exporter.
upper = V((.1925,-.2247,.0293))
lower = V((.1406,-.1637,.1111))
finger = V((.081,-.037,.033))
space = Quaternion(X, math.pi/2)

def orient(forward, side):
    f = forward.normalized()
    h = f.cross(side).normalized()
    return Matrix((f,h.cross(f),h)).transposed().to_quaternion()

def mirrored(q,sign):
    return Quaternion((q.w, q.x, q.y*sign, q.z*sign))

def palm_rotation(f,palm):
    return orient(f,palm) @ orient(finger,palm_normal).inverted()

# Approximate finger proportions in the lowered-arm reference, in millimetres.
# Each entry gives the knuckle offset and two phalanx directions. Keep the
# natural curl already in the bind pose out of the authored flexion angles.
digits = {
    "Thumb": ((-2,-10,38),(13,-9,34),(16,-17,28)),
    "Index": ((74,-31,58),(32,-23,17),(13,-17,9)),
    "Middle": ((80,-35,32),(35,-27,17),(18,-21,9)),
    "Ring": ((83,-41,9),(29,-32,11),(11,-17,5)),
    "Pinky": ((75,-48,-14),(22,-26,6),(11,-17,5)),
}
along_hand = finger.normalized()
palm_normal = along_hand.cross(V((-.001,.017,.072))).normalized()
radial = palm_normal.cross(along_hand)
flex = along_hand.cross(palm_normal)
rad = math.radians

def fingers(setq, curls, spread, flat=False, approval=0.):
    for i,(name,(_,proximal,middle)) in enumerate(digits.items()):
        amount = min(1.,max(0.,curls[i]))
        if i == 0:
            # Opposition takes the pad across the fingers, then the distal
            # joint flexes. The thumb can tuck over a fist or fan out.
            base = (radial*(.70*spread*(1-amount)-.04*amount) + along_hand*(.58+.20*amount)
                    + palm_normal*(.19+.74*amount))
            tip = (radial*(.60*spread*(1-amount)-.75*amount) + along_hand*(.76-.15*amount)
                   + palm_normal*(.12+.18*amount))
            if flat:
                # Keep the thumbs off the striking faces of the palms.
                base=along_hand*.84+radial*.48-palm_normal*.23
                tip=along_hand*.95+radial*.22-palm_normal*.06
            if approval:
                base=base.lerp(radial+along_hand*.10+palm_normal*.11,approval)
                tip=tip.lerp(radial+along_hand*.04,approval)
            root = V(proximal).rotation_difference(base)
            joint = V(middle).rotation_difference(tip)
            setq("HandThumb1",root)
            setq("HandThumb2",root.inverted()@joint)
            setq("HandThumb3",Quaternion(palm_normal,rad(-25*amount)))
            continue
        # Distal flexion follows the middle joint. The outer fingers cup
        # more deeply, with lateral spread only at the knuckle.
        fan = (9,1,-6,-14)[i-1]*spread*(1-amount)
        curl = (68,74,79,82)[i-1]*amount
        rot = Quaternion(palm_normal,rad(fan))
        def bend(segment, degrees):
            return rot @ Quaternion(flex,rad(degrees)) @ V(segment).rotation_difference(along_hand)
        root = bend(proximal,curl)
        middle_q = bend(middle,curl+91*amount)
        setq("Hand"+name+"1",root)
        setq("Hand"+name+"2",root.inverted()@middle_q)
        setq("Hand"+name+"3",Quaternion(middle_q.inverted()@flex,rad(49*amount**1.25)))

def shoulder(position):
    # Slide the shoulder blade forward with the reach and up with elevation.
    x,y,z = position
    lift = max(0., y-1.04)
    reach = max(0., z-.11)
    return Quaternion(U,-.57*reach-.23*max(0.,.19-x)) @ Quaternion(F,.44*lift-.046)

clavicle = V((.15,-.029,-.041))
base = V((.031,1.459,0))

def elbow_pose(position, flare, rotation):
    target = position - (base + rotation @ clavicle)
    aim = target.normalized()
    # Keep a soft elbow even at the outer edge of a reach.
    limit = upper.length+lower.length
    r = max(.16, target.length)
    if r > limit-.045:
        r = limit-.006-.039*math.exp(-(r-limit+.045)/.039)
    along = .5*(r+(upper.length_squared-lower.length_squared)/r)
    pole = V((.48+flare,-.9,-.64))
    bend = (pole-aim*pole.dot(aim)).normalized()
    elbow = aim*along + bend*math.sqrt(max(upper.length_squared-along**2,0))
    fore = aim*r-elbow
    u = orient(elbow,fore) @ orient(upper,lower).inverted()
    v = orient(fore,-elbow) @ orient(lower,-upper).inverted()
    return u, v

def articulation(key):
    pos, direction, palm, _, _, flare = key
    _, fore_q = elbow_pose(pos, flare, shoulder(pos))
    relative = fore_q.inverted() @ palm_rotation(direction, palm)
    axis = lower.normalized()
    z = V((relative.x, relative.y, relative.z)).dot(axis)
    angle = (2*math.atan2(z, relative.w) + math.pi) % math.tau - math.pi
    if angle > rad(148):
        angle -= math.tau
    swing = relative @ Quaternion(axis, -angle)
    if swing.w < 0:
        swing.negate()
    roll = max(-1.62,min(1.58,angle*.82))
    # Keep the wrist within a comfortable flexion range.
    bend = min(swing.angle,.98)
    residual = max(-.42, min(.42,angle-roll))
    wrist = Quaternion(axis,-roll) @ Quaternion(swing.axis,bend) @ Quaternion(axis,roll+residual)
    return roll, wrist.to_exponential_map()

def curve(times, values, t):
    # Nonuniform cubic Hermite. Shared tangents carry velocity through a
    # passing key. Flat intervals remain still for holds and contacts.
    if t<=times[0]:
        return values[0]
    if t>=times[-1]:
        return values[-1]
    k=next(i for i,end in enumerate(times[1:]) if t<=end)
    def tangent(i):
        if i==0 or i==len(times)-1 or values[i-1]==values[i] or values[i]==values[i+1]:
            return values[i]*0.
        return (values[i+1]-values[i-1])*(.84/(times[i+1]-times[i-1]))
    dt=times[k+1]-times[k]
    f=(t-times[k])/dt
    return (values[k] + (values[k+1]-values[k])*f*f*(3-2*f)
            + dt*f*(1-f)*((1-f)*tangent(k)-f*tangent(k+1)))

def action_solver(name,keys):
    times, poses, body = zip(*keys)
    channels=list(zip(*body))
    hands=[]
    for group in zip(*poses):
        wrist=[articulation(h) for h in group]
        hands.append(([h[0] for h in group], [h[5] for h in group],
                      *zip(*wrist), list(zip(*[(*h[3],*h[4]) for h in group]))))

    frozen = name in ('disconnected','lag_spike')
    paired = name in ('slow_clap','film_this','choke_artist','bankroll','rage_quit')
    def solve(time):
        out={}
        def sample(track, t):
            return curve(times,track,t)
        # Gaze anticipates a turn, torso transfers weight, then the limbs
        # settle. The two deliberately glitched actions keep their stops.
        fade = min(1.,time/14.,(times[-1]-time)/18.) if not frozen else 0.
        load = sum(sample(h[0],time).y-.93 for h in hands)
        for j,(bone,k) in enumerate(zip(("Spine","Spine1","Spine2","Spine3"),(.17,.24,.28,.31))):
            t=time+(3-j)*fade
            pitch,yaw,tilt=[sample(row,t) for row in channels[:3]]
            pitch += fade*(1.5*math.sin(time*.081)-1.7*load)
            yaw += fade*(3.2*math.sin(time*.064)+1.2*math.sin(time*.13))
            tilt += fade*1.8*math.sin(time*.076-.8)
            out[bone]=Quaternion(U,rad(yaw*k))@Quaternion(X,rad(pitch*k))@Quaternion(F,rad(tilt*k))
        for j,(bone,k) in enumerate(zip(("Neck","Neck1","Head"),(.22,.32,.46))):
            nod,look,cock=[sample(row,time+fade*(2+j)) for row in channels[3:]]
            nod += fade*(1.7*math.sin(.13*time)-.17*pitch)
            look -= .46*fade*yaw
            out[bone]=Quaternion(U,rad(look*k))@Quaternion(X,rad(nod*k))@Quaternion(F,rad(cock*k))
        for side,(positions,flares,rolls,bends,curls) in enumerate(hands):
            sign=1-2*side
            prefix="Left" if sign==1 else "Right"
            def setq(bone,q):
                out[prefix+bone]=mirrored(q,sign)
            # Offset the hands except where they must touch. The leading
            # shoulder anticipates, while hand rotation trails the elbow.
            t=time if paired else time-sign*fade*1.75
            p=sample(positions,t).copy()
            anticipation=sample(positions,t+2.4*fade)
            delta=sample(positions,t+2.)-sample(positions,t-2.)
            if not frozen:
                p.x += min(.055,abs(delta.y)*.32)
                p.z += min(.045,abs(delta.y)*.23)
                if not paired:
                    p.y += sign*fade*(.014*math.sin(time*.1)-.007)
                    p.x += sign*fade*.017*math.sin(.068*time)
            q=shoulder(anticipation)
            u,v=elbow_pose(p,sample(flares,t-2*fade),q)
            turn=t-fade*(.75 if paired else 2.25)
            v=v@Quaternion(lower.normalized(),sample(rolls,turn))
            setq("Shoulder",q)
            setq("Arm",q.inverted()@u)
            setq("ForeArm",u.inverted()@v)
            setq("Hand",Quaternion(sample(bends,turn-fade)))
            amounts=[sample(row,t+fade*offset) for row,offset in zip(curls,(-2.5,-.9,0.,.8,1.7))]
            if name=="rage_quit" and 12<t<60:
                # Work the two controller inputs in alternation before the toss.
                pressure=math.sin(math.pi*(t-12)/48)*math.sin(.65*t+side*math.pi)
                amounts[0]+=.16*pressure
                amounts[1]-=.09*pressure
            spread=1.
            if name=="slow_clap":
                spread=.32
                amounts[1:]=[a*.45 for a in amounts[1:]]
            blade = name=="slow_clap"
            approval=0.
            if name=="thumbs_up" and side==1:
                approval=max(0.,min(1.,(t-27)/10.,(94-t)/12.))
            if side==1 and name in ("neck_slice","salute","take_a_bow"):
                spread=.22
                blade=True
            fingers(setq,amounts,spread,blade,approval)
        return out
    return solve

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
        for digit,(offset,base_dir,tip_dir) in digits.items():
            p=w+V(offset)*.001
            parent=last
            for j,delta in enumerate((V(base_dir),V(tip_dir),V(tip_dir)*.76)):
                end=p+delta*.001
                parent=joint(last+digit+str(j+1),parent,mirror(p),mirror(end))
                p=end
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
        solve=action_solver(name,keys)
        action=bpy.data.actions.new(name)
        action.use_fake_user=True
        obj.animation_data.action=action
        scene.frame_end=keys[-1][0]+1
        prev={}
        for time in range(scene.frame_end):
            for bone,q in solve(time).items():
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
    obj.animation_data.action=bpy.data.actions["salute"]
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
