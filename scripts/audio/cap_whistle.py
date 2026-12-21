"""One bottle cap falling out of play."""
import numpy as np
from scipy.io.wavfile import write
rate=44100
u=np.arange(round(rate*.41))/(rate*.41)
hz=940*2**(-2.28*u**1.45+.055*np.sin(2*np.pi*4*u)*u)
p=2*np.pi*np.cumsum(hz)/rate
env=(1-np.exp(-110*u))*(1-u**3)**2
tone=np.sin(p)+.10*np.sin(2*p)+.07*np.sin(3*p)
write('cap-whistle.wav',rate,(tone*env*11900).astype(np.int16))
