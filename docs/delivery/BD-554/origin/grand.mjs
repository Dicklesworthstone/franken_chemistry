// Grand-canonical Metropolis with optional fixed bias for interphase crossings.
// The fixed-N sampler and its partition estimator are independent of this code.
import { readFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { kernel, nearest, randomSource } from './rotors.mjs'

export function trajectory(grid, options, crossing) {
  const {length:L, temperature:T, activity, seed, lower, upper, initial,
    proposals, warmup, blocks, steps} = options
  const {cell, energy, cutoff} = kernel(grid)
  const zv = activity*L**3
  if (crossing) {
    const {bias, vapor, liquid} = crossing
    if (!Array.isArray(bias) || bias.length !== upper+1 || lower !== 0 ||
        !bias.every(x => Number.isFinite(x) && Math.abs(x)<=20) ||
        !Number.isInteger(vapor) || !Number.isInteger(liquid) ||
        vapor < lower || vapor >= liquid || liquid > upper) throw Error('invalid crossing design')
  }
  if (![L,T,activity,zv].every(Number.isFinite) || L<=2*cutoff || T<=0 || zv<=0 ||
      ![lower,upper,initial,proposals,warmup,blocks,steps,seed].every(Number.isSafeInteger) ||
      lower<0 || lower>=upper || initial<lower || initial>upper || upper>216 ||
      seed<0 || seed>=2**32 || proposals<1 || proposals>216 || warmup<0 ||
      blocks<2 || steps<1 ||
      warmup+blocks*steps>(crossing ? 660000 : 20000)) throw Error('invalid grand ensemble')
  const random = randomSource(seed)
  const state = new Float64Array(6*(upper+1))
  const trial = 6*upper
  let n = initial
  function orient(i) {
    const z = 2*random()-1, r = Math.sqrt(1-z*z), phi = 2*Math.PI*random()
    state[i+3] = r*Math.cos(phi)
    state[i+4] = r*Math.sin(phi)
    state[i+5] = z
  }
  function pair(i,j) {
    const x = nearest(state[i]-state[j],L)
    const y = nearest(state[i+1]-state[j+1],L)
    const z = nearest(state[i+2]-state[j+2],L)
    const rr = x*x+y*y+z*z
    if (rr >= cutoff*cutoff) return 0
    if (rr === 0) return Infinity
    const r = Math.sqrt(rr)
    return energy(r, cell(
      (state[i+3]*x+state[i+4]*y+state[i+5]*z)/r,
      (state[j+3]*x+state[j+4]*y+state[j+5]*z)/r,
      state[i+3]*state[j+3]+state[i+4]*state[j+4]+state[i+5]*state[j+5]))
  }
  function site(i,except) {
    let u = 0
    for (let j=0; j<6*n; j+=6) if (j!==except) u += pair(i,j)
    return u
  }
  function total() {
    let u = 0
    for (let i=0; i<6*n; i+=6) for (let j=0; j<i; j+=6) u += pair(i,j)
    return u
  }
  const side = Math.ceil(Math.cbrt(n))
  for (let i=0; i<n; ++i) {
    for (let k=0; k<3; ++k) state[6*i+k] = L*(0.5+Math.floor(i/side**k)%side)/side
    orient(6*i)
  }
  let u = total()
  if (!Number.isFinite(u)) throw Error('invalid initial energy')
  // Sample after a fixed number of proposals, never after N proposals or
  // after a successful move. Rejections, including at either wall, count.
  const accept = logRatio => logRatio>=0 || random()<Math.exp(logRatio)
  let added, removed, moved
  function sweep() {
    for (let p=0; p<proposals; ++p) {
      const kind = random()
      if (kind<0.25) {
        if (n===upper) continue
        for (let k=0; k<3; ++k) state[trial+k] = L*random()
        orient(trial)
        const du = site(trial,-1)
        const bias = crossing ? crossing.bias[n+1]-crossing.bias[n] : 0
        if (accept(Math.log(zv/(n+1))-du/T+bias)) {
          state.copyWithin(6*n,trial,trial+6)
          u += du
          n++
          added++
        }
      } else if (kind<0.5) {
        if (n===lower) continue
        const i = 6*Math.floor(random()*n)
        const old = site(i,i)
        const bias = crossing ? crossing.bias[n-1]-crossing.bias[n] : 0
        if (accept(Math.log(n/zv)+old/T+bias)) {
          n--
          state.copyWithin(i,6*n,6*n+6)
          u -= old
          removed++
        }
      } else if (n>0) {
        const i = 6*Math.floor(random()*n)
        state.copyWithin(trial,i,i+6)
        if (random()<0.35) orient(trial)
        else for (let k=0; k<3; ++k) {
          const x = state[i+k]+(2*random()-1)*Math.min(0.8,L/2)
          state[trial+k] = x<0 ? x+L : x>=L ? x-L : x
        }
        const du = site(trial,i)-site(i,i)
        if (accept(-du/T)) {
          state.copyWithin(i,trial,trial+6)
          u += du
          moved++
        }
      }
    }
  }
  added = removed = moved = 0
  for (let s=0; s<warmup; ++s) sweep()
  const records = []
  for (let b=0; b<blocks; ++b) {
    const start = n, counts = Array(upper-lower+1).fill(0)
    const energySums = crossing ? Array(counts.length).fill(0) : null
    let hits = ''
    let sum = 0
    added = removed = moved = 0
    for (let s=0; s<steps; ++s) {
      sweep()
      counts[n-lower]++
      sum += u
      if (crossing) {
        energySums[n] += u
        // Only record a visit after a complete sweep. Collapse consecutive
        // visits to the same side, even with intermediate counts between.
        const side = n<=crossing.vapor ? 'V' : n>=crossing.liquid ? 'L' : ''
        if (side && side!==hits.at(-1)) hits += side
      }
    }
    const direct = total(), drift = Math.abs(direct-u)
    if (!(drift<=1e-5 && Number.isFinite(sum))) throw Error('energy bookkeeping failed')
    const record = {start,end:n,added,removed,moved,counts,mean_U_K:sum/steps,drift_K:drift}
    if (crossing) Object.assign(record,{energySums,hits})
    records.push(record)
    u = direct
  }
  return {seed,records}
}

if (process.argv[1] && import.meta.url===pathToFileURL(process.argv[1]).href) {
  const {grid,jobs,crossing} = JSON.parse(readFileSync(0,'utf8'))
  const rows = jobs.map(job => {
    const row = trajectory(grid,job,crossing)
    console.error('grand stream complete',job.seed)
    return row
  })
  process.stdout.write(JSON.stringify(rows))
}
