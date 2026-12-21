"""Seppong menu sketch 01 — Cap Hop. Run in output/audio."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
R=44100
q=60/112.5
N=int(R*q*64)
mix=np.zeros((N,2))
rng=np.random.default_rng(413)
def place(start,x,pan=0):
 i=round(start*R)%N
 y=x[:,None]*np.sqrt([1-pan,1+pan])
 n=min(N-i,len(x))
 mix[i:i+n]+=y[:n]
 mix[:len(x)-n]+=y[n:]
def beat(s):
 return q*(s/4+.027*(s%2==1))
def pitch(n):return 440*2**((n-69)/12)
tau=2*np.pi
def note(s,n,l,kind,vol=1,pan=0):
 d=l*q/4
 t=np.arange(int((d+.24)*R))/R
 a=tau*pitch(n)*t
 if kind=='lead':
  a+=.16*np.sin(tau*5*t)*np.minimum(t*4,1)+.26*np.exp(-95*t)
  x=.123*(np.sin(a+.75*np.exp(-8*t)*np.sin(2*a))+.26*np.sin(2*a)+.21*np.sin(3*a)+.09*np.sin(5*a))
  x*=.65+.35*np.exp(-8*t)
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
chords=[(41,57,60,64,67),(43,59,62,64,69),(40,55,59,62,67),(45,55,60,64,67),(38,53,57,60,64),(43,53,59,62,69),(36,55,59,62,64),(36,55,58,62,64)]*2
chords[11]=(45,55,61,64,69)
mel=[
'0:76:2 3:79:1 4:81:3 8:84:2 11:81:1 12:79:2',
'0:74:2 3:76:1 4:79:3 10:76:2 12:74:2',
'0:71:2 3:74:1 4:76:3 8:79:2 11:76:1 12:74:2',
'0:72:5 6:69:2 10:72:1 12:76:2',
'0:77:3 4:76:2 7:74:2 10:72:2 12:69:2',
'0:71:2 3:74:1 4:79:4 10:77:1 12:74:2',
'0:76:5 6:74:2 8:72:5',
'2:67:2 5:70:2 8:72:2 11:74:1 12:76:2',
'0:76:2 3:79:1 4:81:3 8:84:2 11:81:1 12:79:2',
'0:74:2 3:76:1 4:79:3 8:81:2 10:83:2 12:86:2',
'0:83:3 4:79:2 7:76:2 10:74:2 12:71:2',
'0:73:4 6:76:2 8:79:2 11:81:1 12:85:2',
'0:86:3 4:84:2 7:81:2 10:77:2 12:76:2',
'0:74:2 3:71:1 4:74:3 8:79:2 11:77:1 12:74:2',
'0:76:4 6:74:2 8:72:5',
'0:70:2 3:67:1 4:64:3 10:67:1 12:70:1 14:72:1']
for i,(root,*chord) in enumerate(chords):
 b=i*16
 for j in range(0,16,2):drum(b+j,'hat',.5 if j%4==0 else .92)
 for j in ([0,6,10] if i%2==0 else [0,7,10]):drum(b+j,'kick',1 if j==0 else .77)
 for j in [4,12]:drum(b+j,'snare',.95)
 if i%4==3:
  drum(b+14,'snare',.46);drum(b+15,'snare',.33)
 for j,n,l in [(0,root,3.4),(5,root+12,.8),(6,root+7,1.55),(8,root,1.6),(10,root+12,1.3),(14,chords[(i+1)%16][0]-1,1.55)]:
  note(b+j,n,l,'bass',.87 if j else 1)
 for j in [2,6,11,14]:
  for k,n in enumerate(chord):note(b+j,n,1.45,'chord',.92 if j!=11 else .62,(-1)**k*.37)
 for event in mel[i].split():
  j,n,l=map(int,event.split(':'));note(b+j,n,l*.88,'lead',.76 if l==1 else 1,-.07)
 if i%2 or i>=8:
  for j,k in zip([7,9,13,15],[0,2,3,1]):note(b+j,chord[k]+12,1.6,'bell',.68,.37)
# Circular stereo room reflections
dry=mix.copy()
for delay,g in [(.031,.075),(.055,.058),(.086,.042),(.127,.03)]:mix+=g*np.roll(dry[:,::-1],round(R*delay),axis=0)
mix=np.tanh(1.48*mix)
mix*=.88/np.max(abs(mix))
write('cap-hop.wav',R,(mix*32767).astype(np.int16))
print('duration',N/R,'peak',abs(mix).max(),'loop step',mix[0]-mix[-1])
