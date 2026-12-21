"""One audition of the opening four bars at each arcade depth."""
from scipy.io.wavfile import read, write
from scipy.signal import resample_poly
import numpy as np
rate, source=read('cap-hop.wav')
source=source.astype(float)/32768
phrase=source[:len(source)//4]
out=[]
for depth in range(2,5):
    ratio=1.15**(depth-1)
    print(depth,round(112.5*ratio,1),round(sum(map(len,out))/rate,2))
    audio=resample_poly(phrase,1000,round(1000*ratio),axis=0)
    audio[:220]*=np.linspace(0,1,220)[:,None]
    audio[-2205:]*=np.linspace(1,0,2205)[:,None]
    out.append(audio)
    if depth<4:
        t=np.arange(round(.8*rate))/rate
        sweep=np.zeros((len(t),2))
        for i,k in enumerate([0,4,7,12,16,19,24]):
            dt=np.maximum(0,t-.097*i)
            a=2*np.pi*220*ratio*2**(k/12)*dt
            tone=.14*(np.sin(a)+.21*np.sin(3*a))*np.exp(-15*dt)*np.minimum(400*dt,1)
            sweep+=tone[:,None]*([1,.6] if i%2 else [.6,1])
        sweep[-600:]*=np.linspace(1,0,600)[:,None]
        out.append(sweep)
mix=np.concatenate(out)
assert np.max(abs(mix))<1
write('cap-hop-overdrive.wav',rate,(mix*32767).astype(np.int16))
