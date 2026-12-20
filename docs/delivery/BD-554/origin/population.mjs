// Canonical particle-number windows for a grand partition sum. All energies are E/k in K.
import { readFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { kernel, nearest, randomSource } from './rotors.mjs'

export function window(grid, options) {
  const {n, length: L, temperature, activity, seed, warmup, blocks, steps, trials, width} = options
  const {cell, energy, cutoff} = kernel(grid)
  const volume = L**3
  const random = randomSource(seed)
  const stretch = Math.exp(width/3)
  const side = Math.ceil(Math.cbrt(n))
  if (!(Number.isInteger(n) && n >= 0 && n <= 216 && L > 2*cutoff*stretch &&
        temperature > 0 && activity > 0 && width > 0 && width <= 0.01 &&
        [warmup,blocks,steps,trials].every(Number.isInteger) && warmup >= 0 && blocks >= 2 &&
        steps > 0 && steps%20 === 0 && trials > 0 && trials <= 64 && warmup+blocks*steps <= 10000)) {
    throw Error('unsupported canonical window')
  }
  const insert = Math.log(activity*volume/(n+1))
  const remove = Math.log(activity*volume/n)
  const state = new Float64Array(6*(n+1))
  const table = new Float64Array(n*n), sites = new Float64Array(n), scratch = new Float64Array(n)
  const shift = Math.min(2,0.24*L/(side || 1))
  const proposal = 6*n
  const invT = 1/temperature
  const lattice = Array.from({length: side**3}, (_, i) => i)
  function rotate(i) {
    const z = 2*random()-1, phi = 2*Math.PI*random(), r = Math.sqrt(1-z*z)
    state[i+3] = r*Math.cos(phi)
    state[i+4] = r*Math.sin(phi)
    state[i+5] = z
  }
  function interaction(i,j,scale) {
    const x = nearest(state[i]-state[j], L)
    const y = nearest(state[i+1]-state[j+1], L)
    const z = nearest(state[i+2]-state[j+2], L)
    const d2 = x*x+y*y+z*z
    if (d2*scale*scale >= cutoff*cutoff) return 0
    if (d2 === 0) return Infinity
    const d = Math.sqrt(d2)
    const a = (x*state[i+3]+y*state[i+4]+z*state[i+5])/d
    const b = (x*state[j+3]+y*state[j+4]+z*state[j+5])/d
    const c = state[i+3]*state[j+3]+state[i+4]*state[j+4]+state[i+5]*state[j+5]
    return energy(d*scale,cell(a,b,c))
  }
  for (let i=0;i<n;i++) {
    const pick = i+Math.floor(random()*(lattice.length-i))
    const site = lattice[pick]
    lattice[pick] = lattice[i]
    for (let k=0;k<3;k++) state[6*i+k] = L*(0.5+Math.floor(site/(side**k))%side)/side
    rotate(6*i)
    for (let j=0;j<i;j++) {
      const u = interaction(6*i,6*j,1)
      if (!Number.isFinite(u)) throw Error('invalid initial packing')
      table[i*n+j] = table[j*n+i] = u
      sites[i] += u
      sites[j] += u
    }
  }
  // Fixed scan of reversible single-rotor moves leaves each canonical law invariant.
  function sweep() {
    let moved = 0
    for (let i=0;i<n;i++) {
      const idx = i*6
      for (let k=0;k<6;k++) state[proposal+k] = state[idx+k]
      if (random() < 0.35) rotate(proposal)
      else for (let k=0;k<3;k++) {
        const v = state[idx+k]+shift*(2*random()-1)
        state[proposal+k] = v<0 ? v+L : v>=L ? v-L : v
      }
      let next = 0
      for (let j=0;j<n;j++) {
        scratch[j] = j===i ? 0 : interaction(proposal,j*6,1)
        next += scratch[j]
      }
      const delta = next-sites[i]
      if (delta > 0 && random() >= Math.exp(-invT*delta)) continue
      moved++
      for (let k=0;k<6;k++) state[idx+k] = state[proposal+k]
      for (let j=0;j<n;j++) {
        sites[j] += scratch[j]-table[i*n+j]
        table[i*n+j] = table[j*n+i] = scratch[j]
      }
      sites[i] = next
    }
    return moved
  }
  const result = []
  const logistic = x => 1/(1+Math.exp(-x))
  for (let i=0;i<warmup;i++) sweep()
  for (let block=0;block<blocks;block++) {
    let up=0, down=0, up2=0, down2=0, plus=0, minus=0, moved=0, u=0, u2=0
    for (let step=0;step<steps;step++) {
      moved += sweep()
      let total=0
      // Average hypothetical reverse moves over every molecule.
      for (let i=0;i<n;i++) {
        const odds = sites[i]*invT-remove
        down += logistic(odds)
        down2 += logistic(odds-Math.LN2)
        total += sites[i]/2
      }
      u += total
      u2 += total*total
      for (let q=0;q<trials;q++) {
        for (let k=0;k<3;k++) state[proposal+k] = L*random()
        rotate(proposal)
        let du = 0
        for (let i=0;i<n;i++) du += interaction(proposal,i*6,1)
        const odds = insert-du*invT
        up += logistic(odds)
        up2 += logistic(odds+Math.LN2)
      }
      // Independent numerical pressure check. Reconstruct every pair from coordinates.
      if (step%20 === 0) {
        let a=0,b=0,current=0
        for (let i=0;i<n;i++) for (let j=0;j<i;j++) {
          a += interaction(i*6,j*6,stretch)
          b += interaction(i*6,j*6,1/stretch)
          current += interaction(i*6,j*6,1)
        }
        if (Math.abs(current-total)>1e-6) throw Error('incremental pair energy drift')
        plus += Math.exp((current-a)*invT)
        minus += Math.exp((current-b)*invT)
      }
    }
    const count = steps*(n || 1)
    const row = [up/(steps*trials),down/count,u/steps,up2/(steps*trials),down2/count,
                 plus*20/steps,minus*20/steps,moved/count,u2/steps]
    if (!row.every(Number.isFinite)) throw Error('invalid window moments')
    result.push(row)
  }
  return {n,seed,blocks:result}
}

if (process.argv[1] && import.meta.url===pathToFileURL(process.argv[1]).href) {
  const {grid, windows} = JSON.parse(readFileSync(0,'utf8'))
  const start = Date.now()
  const rows = []
  for (const options of windows) {
    if (Date.now()-start>2550000) throw Error('window time budget exhausted')
    rows.push(window(grid,options))
    if (rows.length%10===0) console.error('windows', rows.length, '/',windows.length)
  }
  process.stdout.write(JSON.stringify(rows))
}
