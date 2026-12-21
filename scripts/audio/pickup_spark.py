"""Pickup Spark — a rising four-note chip arpeggio."""
import numpy as np
from scipy.io.wavfile import write
rate=44100
t=np.arange(round(rate*.34))/rate
mix=np.zeros_like(t)
for i,n in enumerate([72,76,79,84]):
    u=np.maximum(t-i*.047,0)
    phase=2*np.pi*440*2**((n-69)/12)*u
    env=(1-np.exp(-1300*u))*np.exp(-u*(38 if i<3 else 19))
    mix+=env*(np.sin(phase)+.24*np.sin(3*phase)+.11*np.sin(5*phase)*np.exp(-42*u))
mix*=np.minimum(1,(t[-1]-t)/.04)
write('pickup-spark.wav',rate,(mix*14800/np.max(abs(mix))).astype(np.int16))
