"""Seppong levels 1–2 — Sunny Side Up. Run in output/audio."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
R=44100
q=60/126
N=int(R*q*96)
mix=np.zeros((N,2))
rng=np.random.default_rng(413)
def place(start,x,pan=0):
 i=round(start*R)%N
 y=x[:,None]*np.sqrt([1-pan,1+pan])
 n=min(N-i,len(x))
 mix[i:i+n]+=y[:n]
 mix[:len(x)-n]+=y[n:]
def beat(s):
 return q*(s/4+.016*(s%2==1))
def pitch(n):return 440*2**((n-69)/12)
tau=2*np.pi
def note(s,n,l,kind,vol=1,pan=0):
 d=l*q/4
 t=np.arange(int((d+.24)*R))/R
 a=tau*pitch(n)*t
 if kind=='lead':
  a+=.16*np.sin(tau*5*t)*np.minimum(t*4,1)+.26*np.exp(-95*t)
  x=.102*(np.sin(a+1.52*np.exp(-14*t)*np.sin(2*a))+.26*np.sin(2*a)+.21*np.sin(3*a)+.09*np.sin(5*a))
  x*=.48+.52*np.exp(-8*t)
 elif kind=='chord':
  x=.046*np.sin(a+(1.6*np.exp(-14*t)+.23)*np.sin(a*2.002))*np.exp(-5*t)
 elif kind=='bell':
  x=.065*(np.sin(a+1.4*np.exp(-14*t)*np.sin(a*3))+.16*np.sin(2.01*a))*np.exp(-5*t)
 elif kind=='bass':
  x=.21*(np.sin(a+.46*np.exp(-12*t)*np.sin(a))+.35*np.sin(2*a)+.16*np.sin(3*a)+.075*np.sin(5*a))*(.64+.36*np.exp(-12*t))
 x*=vol*np.minimum(t/.005,1)*np.exp(-np.maximum(t-d,0)*(55 if kind!='bell' else 24))
 place(beat(s),x,pan)
 if kind in ('lead','bell'):
  place(beat(s)+q*.75,x*.18,.47)
  place(beat(s)+q*1.5,x*.075,-.48)
def drum(s,k,v=1):
 t=np.arange(int(.33*R))/R
 noise=rng.normal(size=len(t))
 if k=='kick':x=.41*np.sin(tau*(51*t+2.25*(1-np.exp(-58*t))))*np.exp(-17*t)
 if k=='snare':
  hiss=sosfilt(butter(2,[1200,8800],fs=R,btype='bandpass',output='sos'),noise)
  x=(.135*hiss+.13*np.sin(tau*(182*t+.48*(1-np.exp(-70*t))))*np.exp(-17*t))*np.exp(-18*t)
 if k=='hat':
  x=.046*sosfilt(butter(3,6800,fs=R,btype='high',output='sos'),noise)*np.exp(-(23 if s%16==14 else 68)*t)
 place(beat(s),x*v*np.minimum(t/.0015,1),-.28 if k=='hat' else 0)
# 8-bar hook, 8-bar mallet break, varied return
D=(38,54,57,61,64)
G=(43,55,59,62,69)
A=(45,55,57,61,64)
Bm=(35,54,57,59,62)
Em=(40,55,59,62,66)
Fsm=(42,54,57,61,64)
B7=(35,57,59,63,66)
hook=[D,G,Bm,A,D,Fsm,G,A]
chords=hook+[Em,A,Fsm,B7,Em,G,A,A]+hook
mel=[
'0:69:2 2:74:2 5:78:3 10:76:2 12:74:3',
'2:71:2 4:74:2 7:79:4 12:78:1 14:76:1',
'0:78:3 4:74:2 7:71:3 12:69:2',
'0:73:3 3:74:1 4:76:4 12:69:1 14:73:1',
'0:74:2 2:78:2 5:81:4 10:78:2 12:76:2',
'0:73:4 6:69:2 8:73:2 11:76:3',
'0:74:2 2:71:2 5:67:3 10:71:2 12:74:3',
'0:73:3 4:76:2 7:81:4 12:79:2 14:76:2',
'0:67:3 4:71:2 6:74:2 10:78:3',
'0:76:3 4:73:2 6:69:2 10:67:3',
'0:66:3 4:69:2 6:73:2 10:76:3',
'0:75:3 4:78:2 6:81:2 10:83:3',
'0:79:4 6:78:2 8:76:3 12:71:2',
'0:74:4 6:71:2 8:67:3 12:71:2',
'0:69:3 4:73:3 8:76:3 12:79:3',
'0:81:6 10:76:2 12:73:2 14:69:2']
mel+=mel[:6]+['0:79:3 4:78:1 6:74:3 10:71:2 12:74:2','0:76:3 4:73:3 8:69:2 12:64:1 14:67:1']
for i,(root,*chord) in enumerate(chords):
 b=i*16
 bridge=8<=i<16
 for j in range(0,16,2):
  drum(b+j,'hat',.37 if j%4==0 else .78)
 for j in ([0,7,10] if bridge else [0,6,8,14] if i%2 else [0,5,8]):
  drum(b+j,'kick',.84 if j%4==0 else .55)
 for j in [4,12]:drum(b+j,'snare',.75)
 if i%8==7:
  for j in [10,13,14,15]:drum(b+j,'snare',.23+(j-10)*.075)
 for j,n,l in [(0,root,2.7),(3,root+7,1),(6,root+12,1.7),(8,root,2.7),(11,root+7,1.3),(14,chords[(i+1)%24][0]-1,1.4)]:
  note(b+j,n,l,'bass',.84 if j else 1)
 for j in ([2,7,10] if bridge else [2,6,10,14]):
  for k,n in enumerate(chord):note(b+j,n,1.1,'chord',.78,(-1)**k*.45)
 for event in mel[i].split():
  j,n,l=map(int,event.split(':'))
  note(b+j,n,l*.93,'bell' if 8<=i<12 else 'lead',1.45 if 8<=i<12 else 1,-.12)
  if i>=16 and l>=3:note(b+j,n-12,l*.87,'lead',.46,.24)
 if i%2==0 or bridge:
  for j,k in zip([9,11,13,15],[0,1,2,1]):
   note(b+j,chord[k]+12,1.45,'bell',.56,.54)
# Circular stereo room reflections
dry=mix.copy()
for delay,g in [(.031,.075),(.055,.058),(.086,.042),(.127,.03)]:mix+=g*np.roll(dry[:,::-1],round(R*delay),axis=0)
mix=np.tanh(1.48*mix)
mix*=.78/np.max(abs(mix))
write('sunny-side-up.wav',R,(mix*32767).astype(np.int16))
print('duration',N/R,'peak',abs(mix).max(),'loop step',mix[0]-mix[-1])
