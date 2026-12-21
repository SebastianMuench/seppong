"""Soft chip blip for a wall rebound."""
import numpy as np
from scipy.io.wavfile import write
rate=44100
t=np.arange(round(rate*.098))/rate
phase=2*np.pi*(523.25*t-1.6*(1-np.exp(-118*t)))
env=(1-np.exp(-950*t))*np.exp(-45*t)*np.minimum(1,(t[-1]-t)/.02)
tone=np.sin(phase)+.17*np.sin(3*phase)*np.exp(-42*t)+.06*np.sin(5*phase)*np.exp(-85*t)
write('wall-blip.wav',rate,(tone*env*13700).astype(np.int16))
