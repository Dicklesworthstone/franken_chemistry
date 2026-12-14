import itertools,runpy,json
m=runpy.run_path('predict.py')
data=[]
for i,j in itertools.combinations(range(1,6),2):
    tm,h=m['cards']('sugar',[i,j],100)
    te,x=m['invariant'](tm,h)
    curve=[m['point'](tm,h,[k/1000,(1000-k)/1000])[0] for k in range(1,1000)]
    data.append(dict(pair=[i,j],ideal_eutectic_K=te,x=x,low=min(tm),liquidus_K=curve))
print(json.dumps(dict(colour='Estimated',admitted=False,grants=[],rows=data),allow_nan=False))
