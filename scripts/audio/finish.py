"""Render Seppong's specialty effects and assemble the selected audio."""
import subprocess
from zipfile import ZipFile
import numpy as np
from audio_files import OUTPUT, read, write
from scipy.signal import butter,sosfilt,resample

R=44100
rng=np.random.default_rng(945)
tau=2*np.pi
def clock(d):
    return np.arange(round(d*R))/R
def noise(t,lo,hi):
    x=sosfilt(butter(2,[lo,hi],fs=R,btype='bandpass',output='sos'),rng.standard_normal(len(t)))
    return x/x.std()
def wave(name):
    rate,x=read(name+'.wav')
    assert rate==R
    return x.astype(float)/32768
def render(name,x,peak=None):
    if peak:
        x=x*np.minimum(1,clock(len(x)/R)*3600)*np.minimum(1,clock(len(x)/R)[::-1]*85)
        x*=peak/np.max(abs(x))
    assert np.isfinite(x).all() and np.max(abs(x))<1
    write(name+'.wav',R,np.round(x*32767).astype(np.int16))

# A hollow metal shell with two prominent modes and a shorter clapper rattle.
t=clock(.52)
x=.32*noise(t,1000,7000)*np.exp(-235*t)
for f,a,d in [(535,.76,.116),(801,.59,.086),(829,.14,.088),(1307,.23,.056),(1893,.17,.052),(3073,.24,.024),(4400,.11,.015)]:
    x+=a*np.sin(tau*f*t+.22*np.exp(-95*t))*np.exp(-t/d)
x+=.15*noise(t,630,2900)*np.exp(-240*abs(t-.014))
render('cowbell',np.tanh(x*1.25),.57)

# One pulse per wave. Keep the low end centered, add overtones for phone speakers.
t=clock(.86)
a=tau*(47*t+2.7*(1-np.exp(-43*t))+2.15*(1-np.exp(-8*t)))
punch=np.sin(a)+.32*np.sin(2*a)+.24*np.sin(3*a)+.14*np.sin(4*a)
body=np.tanh(1.63*punch)*np.exp(-4.7*t)
body+=.2*noise(t,800,4000)*np.exp(-145*t)+.18*np.sin(5*a)*np.exp(-16*t)
render('partybox-pulse',body,.73)

# A soft air burst opens into a zipping string, with a second transient on contact.
t=clock(.25)
u=t/.25
air=noise(t,1300,7900)*.26*np.exp(-17*t)+noise(t,380,1500)*.33*np.exp(-34*t)
p=tau*np.cumsum(410+1280*u**.68)/R
twang=np.sin(p+.62*np.sin(p*1.5))*.46*np.sin(np.pi*u)**.65*np.exp(-7*t)
render('web-shot',np.tanh(air+twang),.54)
t=clock(.31)
a=tau*(274*t+3.1*(1-np.exp(-68*t)))+.47*np.sin(t*143)
x=.46*noise(t,620,2900)*np.exp(-119*t)+(.64*np.sin(a)+.22*np.sin(2.07*a))*np.exp(-17*t)
render('web-stick',x,.46)

# Scratch the actual menu tune back and forth. Leave the payoff silent.
menu=wave('cap-hop')
t=clock(.48)
speed=np.interp(t,[0,.045,.112,.156,.23,.32,.38,.48],[1.35,2.4,.04,-2.05,-.2,1.3,-.74,0])
pos=R*1.01+np.cumsum(speed)
groove=np.interp(pos,np.arange(len(menu)),menu.mean(axis=1))
vinyl=noise(t,1200,6500)*.047
x=sosfilt(butter(2,[360,6000],fs=R,btype='bandpass',output='sos'),groove)*2.65
x=(x+vinyl)*np.minimum(1,abs(speed)*1.6)*np.minimum(1,(.48-t)*12)
render('record-scratch',np.tanh(x),.61)

# Resample the complete periodic menu arrangement. Zoom clips are the approved interludes.
demo=wave('cap-hop-overdrive')
offset=0
for depth in (2,3,4):
    ratio=1.15**(depth-1)
    render('overdrive-'+str(depth),resample(menu,round(len(menu)/ratio),axis=0))
    offset+=int(np.ceil(len(menu)//4*1000/round(1000*ratio)))
    if depth<4:
        render('zoom-'+str(depth)+'-'+str(depth+1),demo[offset:offset+round(.8*R)])
        offset+=round(.8*R)
assert offset==len(demo)

# An audition only. In the game the individual clips are triggered by the simulation.
reel=np.zeros((R*18,2))
def put(s,name,pan=0,gain=1,length=None):
    x=wave(name)
    if length: x=x[:round(R*length)]
    if x.ndim==1: x=x[:,None]
    start=round(s*R)
    reel[start:start+len(x)]+=x*gain*np.sqrt([1-pan,1+pan])
for i in range(3):put(.15+1.8*i,'cowbell')
for i in range(8):put(4.65+i*1.1,'partybox-pulse',(-1)**(i+1)*.26)
for s in [13.5,15.5]:
    put(s,'web-shot')
    put(s+.25,'web-stick')
put(16.2,'overdrive-4',gain=.72,length=.96)
put(17.16,'record-scratch')
render('special-effects-preview',reel)

loops=['cap-hop','sunny-side-up','bottle-boogie','pixel-parade','after-dark','overdrive-2','overdrive-3','overdrive-4']
stings=['caps-off','last-drop','zoom-2-3','zoom-3-4','record-scratch']
sounds=['paddle-clink','stone-split','wall-blip','pickup-spark','cap-whistle','fountain-fizz','cowbell','partybox-pulse','web-shot','web-stick']
selected=loops+stings+sounds
for name in selected+['special-effects-preview']:
    raw=subprocess.check_output(['ffmpeg','-loglevel','error','-i',OUTPUT / (name+'.ogg'),'-ar',str(R),'-ac','2','-f','f32le','-'])
    samples=np.frombuffer(raw,dtype='<f4').reshape(-1,2)
    assert np.isfinite(samples).all() and .015<abs(samples).max()<1
    assert abs(len(samples)-len(wave(name)))<=128
    print(name,round(len(samples)/R,3),'peak dB',round(float(20*np.log10(abs(samples).max())),1))
groups = [('loops', loops), ('stings', stings), ('effects', sounds)]
cue_sheet = OUTPUT / 'cue-sheet.txt'
cue_sheet.write_text(''.join(f'{group}/{name}.ogg\n' for group, names in groups for name in names), encoding='utf-8')
with ZipFile(OUTPUT / 'seppong-audio.zip', 'w') as archive:
    for group, names in groups:
        for name in names:
            archive.write(OUTPUT / (name + '.ogg'), f'{group}/{name}.ogg')
    archive.write(cue_sheet, cue_sheet.name)
