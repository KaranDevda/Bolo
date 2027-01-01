/** Loudness of a block of samples, measured as the core measures it. */
export const rms = (samples: ArrayLike<number>) => {
  let sum = 0;
  for (let i = 0; i < samples.length; i++) sum += samples[i]! ** 2;
  return samples.length ? Math.sqrt(sum / samples.length) : 0;
};
