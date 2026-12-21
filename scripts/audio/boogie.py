"""Seppong levels 3–4 — Bottle Boogie. Run in output/audio."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
R=44100
q=60/135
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
 return q*(s/4+.024*(s%2==1))
def pitch(n):return 440*2**((n-69)/12)
tau=2*np.pi
def note(s,n,l,kind,vol=1,pan=0):
 d=l*q/4
 t=np.arange(int((d+.24)*R))/R
 a=tau*pitch(n)*t
 if kind=='lead':
  a+=.16*np.sin(tau*5*t)*np.minimum(t*4,1)+.26*np.exp(-95*t)
  x=.095*(np.sin(a+(.38+.75*np.exp(-18*t))*np.sin(2*a))+.26*np.sin(2*a)+.21*np.sin(3*a)+.09*np.sin(5*a))
  x*=.7+.3*np.exp(-8*t)
 elif kind=='chord':
  x=.046*np.sin(a+(1.6*np.exp(-14*t)+.23)*np.sin(a*2.002))*np.exp(-5*t)
 elif kind=='bell':
  x=.065*(np.sin(a+1.4*np.exp(-14*t)*np.sin(a*3))+.16*np.sin(2.01*a))*np.exp(-5*t)
 elif kind=='bass':
  x=.21*(np.sin(a+1.14*np.exp(-25*t)*np.sin(a))+.35*np.sin(2*a)+.23*np.sin(3*a)+.075*np.sin(5*a))*(.64+.36*np.exp(-12*t))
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
# E Dorian, alternating slap bass and short electric-key stabs.
Em=(40,55,59,62,66)
A=(45,55,59,61,64)
G=(43,54,59,62,69)
Bm=(35,57,62,66,69)
C=(36,55,59,62,64)
D=(38,54,57,60,64)
B7=(35,57,63,66,68)
hook=[Em,A,Em,A,G,D,Em,B7]
changes=hook+[C,D,Bm,Em,C,D,A,B7]+hook
# Sixteenth positions, note, length
riff=[
'0:76:2 3:79:1 5:81:1 6:83:3 11:79:1 12:76:2',
'2:73:2 5:76:1 6:79:2 9:81:3',
'0:76:2 3:79:1 5:81:1 6:83:3 10:86:2 13:83:2',
'0:85:3 4:83:1 6:81:3 11:79:1 13:76:2',
'0:74:2 3:71:2 6:74:2 9:78:3 13:79:2',
'0:81:3 4:78:2 7:76:1 8:74:3',
'0:71:1 2:74:1 3:76:3 7:71:1 9:74:1 10:76:3',
'2:75:2 5:78:2 8:83:3 14:75:1',
'0:76:5 6:79:2 9:83:3',
'0:81:5 6:78:2 9:74:3',
'0:71:3 4:74:3 8:78:3 12:81:2',
'0:79:6 9:76:2 12:71:2',
'0:72:2 3:76:3 7:79:3 12:83:2',
'0:84:3 4:81:3 8:78:3 12:74:2',
'0:73:2 2:76:2 4:79:2 6:81:4 12:79:2',
'0:78:4 6:75:2 8:71:3']
riff+=riff[:6]+['0:83:2 3:79:2 6:76:3 10:74:1 12:71:2','0:75:3 4:78:2 7:83:2 10:78:1 12:75:1 14:71:1']
for i,(root,*keys) in enumerate(changes):
 b=16*i
 bridge=8<=i<12
 for j in range(16):
  if j%2==0 or (j%4==3 and not bridge):drum(b+j,'hat',[.45,0,.91,.26][j%4])
 for j in ([0,6,10] if bridge else [0,3,6,10,14] if i%2 else [0,6,8,11]):
  drum(b+j,'kick',.94 if j%4==0 else .58)
 for j in [4,12]:drum(b+j,'snare',.87)
 if i%4==3:
  for j in [7,10,14,15]:drum(b+j,'snare',.32 if j<14 else .55)
 nextroot=changes[(i+1)%24][0]
 bass=[(0,0,2.4),(3,12,.7),(5,7,.7),(6,10,1.3),(8,12,1.5),(11,7,.8),(13,0,1)]
 if i%2:bass=[(0,0,1.5),(3,7,1),(6,12,2.4),(10,0,1.4),(12,7,.9),(14,12,.65)]
 if bridge:bass=[(0,0,4),(6,7,1.6),(10,12,2.6)]
 for j,offset,d in bass:
  note(b+j,root+offset,d,'bass',.98 if offset==0 else .72)
 note(b+15,nextroot-1,.78,'bass',.68)
 for j in ([2,10] if bridge else [2,7,10,13] if i%2 else [2,5,10,14]):
  for k,n in enumerate(keys):note(b+j,n,2.7 if bridge else .89,'chord',.92,(-1)**k*.44)
 for event in riff[i].split():
  j,n,d=map(int,event.split(':'))
  note(b+j,n,d*.86,'lead',.95 if d>1 else .79,-.12)
  if i>=16:note(b+j,n-12,d*.68,'chord',.92,.17)
 if i%2 or bridge:
  for j,k in zip([11,12,14,15],[0,1,2,1]):
   note(b+j,keys[k]+12,.8,'bell',.82,.5)
# Circular stereo room reflections
dry=mix.copy()
for delay,g in [(.031,.075),(.055,.058),(.086,.042),(.127,.03)]:mix+=g*np.roll(dry[:,::-1],round(R*delay),axis=0)
mix=np.tanh(1.48*mix)
mix*=.78/np.max(abs(mix))
write('bottle-boogie.wav',R,(mix*32767).astype(np.int16))
print('duration',N/R,'peak',abs(mix).max(),'loop step',mix[0]-mix[-1])
