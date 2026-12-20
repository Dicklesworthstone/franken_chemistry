// Fixed-N Metropolis for the actual rigid pair mesh. Coordinates are Å, energies are E/k in K.
// Only the structured driver supplies the frozen grid. This file is also imported by the numerical tests.
import { readFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'

export function randomSource(seed) {
  // xoshiro128** with four nonzero starting words, then discard startup draws.
  let a = seed | 0, b = 0x68bc21eb, c = 0x02e5be93, d = 0x967a889b
  const rot = (x, k) => (x << k) | (x >>> (32 - k))
  function random() {
    const out = Math.imul(rot(Math.imul(b, 5), 7), 9)
    const t = b << 9
    c ^= a
    d ^= b
    b ^= c
    a ^= d
    c ^= t
    d = rot(d, 11)
    return (out >>> 0) / 4294967296
  }
  for (let i = 0; i < 128; ++i) random()
  return random
}

export function kernel({knots, polynomials, boundaries, cells}) {
  const last = knots.length - 1
  const coeff = new Float64Array(polynomials.flat(2))
  const bin = x => x <= boundaries[0] ? 0 : x <= boundaries[1] ? 1 : 2
  function cell(ax, bx, ab) {
    const den = Math.sqrt(Math.max((1-ax*ax)*(1-bx*bx), 1e-30))
    const azimuth = (ab-ax*bx)*(ax*bx < 0 ? -1 : 1)/den
    // Four equal azimuth bins. Same head-tail and exchange quotient as triangle.cells.
    const k = azimuth > Math.SQRT1_2 ? 0 : azimuth > 0 ? 1 : azimuth > -Math.SQRT1_2 ? 2 : 3
    return cells[bin(Math.abs(ax))][bin(Math.abs(bx))][k]
  }
  function energy(r, index) {
    if (r >= knots[last]) return 0
    if (r < knots[0]) return Infinity
    let lo = 0, hi = last
    while (hi-lo > 1) {
      const mid = (lo+hi) >>> 1
      if (r < knots[mid]) hi = mid
      else lo = mid
    }
    const x = r-knots[lo], k = 4*(index*last+lo)
    return ((coeff[k]*x+coeff[k+1])*x+coeff[k+2])*x+coeff[k+3]
  }
  return {cell, energy, cutoff: knots[last]}
}

export function nearest(d, L) {
  return d > L/2 ? d-L : d < -L/2 ? d+L : d
}

export function sample(grid, options) {
  const {side, length:L, temperature, seed, burn, steps, insertions, shift, logVolumes} = options
  const n = options.particles ?? side**3, beta = 1/temperature
  const random = randomSource(seed)
  const {cell, energy, cutoff} = kernel(grid)
  const scales = logVolumes.map(x => Math.exp(x/3))
  const range = cutoff/Math.min(...scales)
  if (!(L/2 > range && Number.isInteger(n) && n >= 1 && n <= side**3 && side <= 6 && side >= 1 && temperature > 0 &&
        Number.isInteger(side) && steps > 0 && burn >= 0 && steps+burn <= 30000 &&
        insertions > 0 && insertions <= 64 && shift > 0 && shift < L/2)) throw Error('invalid box or run size')
  const state = new Float64Array(6*n)
  const trial = new Float64Array(6)
  const change = new Float64Array(scales.length)
  function orient(s, i) {
    const z = 2*random()-1, phi = 2*Math.PI*random(), r = Math.sqrt(1-z*z)
    s[i+3] = r*Math.cos(phi)
    s[i+4] = r*Math.sin(phi)
    s[i+5] = z
  }
  for (let i = 0; i < n; ++i) {
    for (let j = 0; j < 3; ++j) state[6*i+j] = L*(0.5+Math.floor(i/(side**j))%side)/side
    orient(state, 6*i)
  }
  // Sum partners of a real or test rotor. During measurement count each pair once.
  function neighbors(p, off, skip, measure) {
    let sum = 0
    const max = measure ? range : cutoff
    const last = measure ? off : state.length
    for (let i = 0; i < last; i += 6) {
      if (i === skip) continue
      const x = nearest(state[i]-p[off], L)
      const y = nearest(state[i+1]-p[off+1], L)
      const z = nearest(state[i+2]-p[off+2], L)
      const d2 = x*x+y*y+z*z
      if (d2 >= max*max) continue
      if (d2 === 0) return Infinity
      const r = Math.sqrt(d2)
      const a = (x*p[off+3]+y*p[off+4]+z*p[off+5])/r
      const b = (x*state[i+3]+y*state[i+4]+z*state[i+5])/r
      const c = p[off+3]*state[i+3]+p[off+4]*state[i+4]+p[off+5]*state[i+5]
      const k = cell(a, b, c)
      const u = energy(r, k)
      sum += u
      if (measure) {
        for (let j = 0; j < scales.length; ++j) change[j] += energy(r*scales[j], k)-u
      }
    }
    return sum
  }
  let accepted = 0
  const trace = []
  for (let step = -burn; step < steps; ++step) {
    for (let i = 0; i < state.length; i += 6) {
      const previous = neighbors(state, i, i, false)
      if (!Number.isFinite(previous)) throw Error('overlapping sites')
      // Either translate one center or independently redraw its unit axis.
      for (let j = 0; j < 6; ++j) trial[j] = state[i+j]
      if (random() < 0.35) orient(trial, 0)
      else for (let j = 0; j < 3; ++j) {
        const v = trial[j]+shift*(2*random()-1)
        trial[j] = v < 0 ? v+L : v >= L ? v-L : v
      }
      const delta = neighbors(trial, 0, i, false)-previous
      if (delta <= 0 || random() < Math.exp(-beta*delta)) {
        state.set(trial, i)
        if (step >= 0) ++accepted
      }
    }
    if (step < 0) continue
    let total = 0, weight = 0, sq = 0, largest = 0
    change.fill(0)
    for (let i = 0; i < state.length; i += 6) total += neighbors(state, i, i, true)
    for (let q = 0; q < insertions; ++q) {
      for (let j = 0; j < 3; ++j) trial[j] = L*random()
      orient(trial, 0)
      const w = Math.exp(-beta*neighbors(trial, 0, -1, false))
      weight += w
      sq += w*w
      largest = Math.max(w, largest)
    }
    const row = [total/n, weight/insertions, sq/insertions, largest, ...change.map(v => Math.exp(-beta*v))]
    if (!row.every(Number.isFinite)) throw Error('unresolved energy or weight')
    trace.push(row)
  }
  return {acceptance: accepted/(steps*n), trace}
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const {grid, options} = JSON.parse(readFileSync(0, 'utf8'))
  process.stdout.write(JSON.stringify(sample(grid, options)))
}
