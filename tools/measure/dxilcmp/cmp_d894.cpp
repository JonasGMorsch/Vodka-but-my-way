// Runs translations of the water program d894b34b80070ea1 on the card with the same made-up inputs and compares what they write. (12/24)
// usage: cmp_d894 <reference.dxil> <other.dxil> [...]
#define NOMINMAX
#include <windows.h>
#include <d3d12.h>
#include <dxgi1_6.h>
#include <wrl/client.h>
#include <vector>
#include <string>
#include <fstream>
#include <random>
#include <cmath>
#include <cstdio>
#include <algorithm>
#include <map>
using Microsoft::WRL::ComPtr; using std::vector;
#define CK(x) do{HRESULT h_=(x); if(FAILED(h_)){printf("failed %s: %08lx\n",#x,(unsigned long)h_); exit(1);} }while(0)
const UINT W=1024;
ComPtr<ID3D12Device> dev; ComPtr<ID3D12CommandQueue> q; ComPtr<ID3D12CommandAllocator> al; ComPtr<ID3D12GraphicsCommandList> cl; ComPtr<ID3D12Fence> fence; UINT64 fv=0; HANDLE ev;
ComPtr<ID3D12Resource> buf(UINT64 n,D3D12_HEAP_TYPE t,D3D12_RESOURCE_STATES s){D3D12_HEAP_PROPERTIES h{t};D3D12_RESOURCE_DESC d{D3D12_RESOURCE_DIMENSION_BUFFER,0,n,1,1,1,DXGI_FORMAT_UNKNOWN,{1,0},D3D12_TEXTURE_LAYOUT_ROW_MAJOR,D3D12_RESOURCE_FLAG_NONE};ComPtr<ID3D12Resource> r;CK(dev->CreateCommittedResource(&h,D3D12_HEAP_FLAG_NONE,&d,s,nullptr,IID_PPV_ARGS(&r)));return r;}
ComPtr<ID3D12Resource> up(const void*p,UINT64 n){auto r=buf((n+255)&~255ull,D3D12_HEAP_TYPE_UPLOAD,D3D12_RESOURCE_STATE_GENERIC_READ);void*m;CK(r->Map(0,nullptr,&m));memcpy(m,p,n);r->Unmap(0,nullptr);return r;}
ComPtr<ID3D12Resource> tex(UINT w,UINT arr,DXGI_FORMAT f,bool uav,D3D12_RESOURCE_STATES s){D3D12_HEAP_PROPERTIES h{D3D12_HEAP_TYPE_DEFAULT};D3D12_RESOURCE_DESC d{D3D12_RESOURCE_DIMENSION_TEXTURE2D,0,w,w,(UINT16)arr,1,f,{1,0},D3D12_TEXTURE_LAYOUT_UNKNOWN,uav?D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS:D3D12_RESOURCE_FLAG_NONE};ComPtr<ID3D12Resource> r;CK(dev->CreateCommittedResource(&h,D3D12_HEAP_FLAG_NONE,&d,s,nullptr,IID_PPV_ARGS(&r)));return r;}
void run(){CK(cl->Close());ID3D12CommandList*l=cl.Get();q->ExecuteCommandLists(1,&l);CK(q->Signal(fence.Get(),++fv));CK(fence->SetEventOnCompletion(fv,ev));if(WaitForSingleObject(ev,20000)){printf("the card did not finish\n");exit(1);}CK(dev->GetDeviceRemovedReason());CK(al->Reset());CK(cl->Reset(al.Get(),nullptr));}
int main(int c,char**v){
  ComPtr<IDXGIFactory6> fac;CK(CreateDXGIFactory2(0,IID_PPV_ARGS(&fac)));ComPtr<IDXGIAdapter1> ad;CK(fac->EnumAdapterByGpuPreference(0,DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,IID_PPV_ARGS(&ad)));
  DXGI_ADAPTER_DESC1 ds;ad->GetDesc1(&ds);printf("%ls\n",ds.Description);
  CK(D3D12CreateDevice(ad.Get(),D3D_FEATURE_LEVEL_12_0,IID_PPV_ARGS(&dev)));
  D3D12_COMMAND_QUEUE_DESC qd{D3D12_COMMAND_LIST_TYPE_DIRECT};CK(dev->CreateCommandQueue(&qd,IID_PPV_ARGS(&q)));CK(dev->CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT,IID_PPV_ARGS(&al)));CK(dev->CreateCommandList(0,D3D12_COMMAND_LIST_TYPE_DIRECT,al.Get(),nullptr,IID_PPV_ARGS(&cl)));CK(dev->CreateFence(0,D3D12_FENCE_FLAG_NONE,IID_PPV_ARGS(&fence)));ev=CreateEvent(0,0,0,0);
  // b0 s0; b128,b129 s1; table: t0..t6 s2, u0 s2; static sampler s0
  D3D12_DESCRIPTOR_RANGE rg[2]={{D3D12_DESCRIPTOR_RANGE_TYPE_SRV,7,0,2,0},{D3D12_DESCRIPTOR_RANGE_TYPE_UAV,1,0,2,7}};
  D3D12_ROOT_PARAMETER rp[4]={};for(int i=0;i<3;i++){rp[i].ParameterType=D3D12_ROOT_PARAMETER_TYPE_CBV;rp[i].Descriptor={i==0?0u:127u+i,i==0?0u:1u};}rp[3].ParameterType=D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE;rp[3].DescriptorTable={2,rg};
  D3D12_STATIC_SAMPLER_DESC ss{D3D12_FILTER_MIN_MAG_MIP_LINEAR,D3D12_TEXTURE_ADDRESS_MODE_WRAP,D3D12_TEXTURE_ADDRESS_MODE_WRAP,D3D12_TEXTURE_ADDRESS_MODE_WRAP};ss.MaxLOD=100;ss.ComparisonFunc=D3D12_COMPARISON_FUNC_NEVER;
  D3D12_ROOT_SIGNATURE_DESC rd{4,rp,1,&ss,D3D12_ROOT_SIGNATURE_FLAG_NONE};ComPtr<ID3DBlob> b,e;CK(D3D12SerializeRootSignature(&rd,D3D_ROOT_SIGNATURE_VERSION_1,&b,&e));ComPtr<ID3D12RootSignature> rs;CK(dev->CreateRootSignature(0,b->GetBufferPointer(),b->GetBufferSize(),IID_PPV_ARGS(&rs)));
  vector<ComPtr<ID3D12PipelineState>> ps;for(int i=1;i<c;i++){std::ifstream f(v[i],std::ios::binary);vector<char> d((std::istreambuf_iterator<char>(f)),{});D3D12_COMPUTE_PIPELINE_STATE_DESC p{};p.pRootSignature=rs.Get();p.CS={d.data(),d.size()};ComPtr<ID3D12PipelineState> o;HRESULT h=dev->CreateComputePipelineState(&p,IID_PPV_ARGS(&o));if(FAILED(h)){printf("%s refused %08lx\n",v[i],(unsigned long)h);return 1;}ps.push_back(o);}
  D3D12_DESCRIPTOR_HEAP_DESC hd{D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,8,D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE};ComPtr<ID3D12DescriptorHeap> heap;CK(dev->CreateDescriptorHeap(&hd,IID_PPV_ARGS(&heap)));UINT inc=dev->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
  auto prev=tex(W,1,DXGI_FORMAT_R32_FLOAT,false,D3D12_RESOURCE_STATE_COPY_DEST),prev2=tex(W,1,DXGI_FORMAT_R32_FLOAT,false,D3D12_RESOURCE_STATE_COPY_DEST),flag=tex(W,1,DXGI_FORMAT_R32_UINT,false,D3D12_RESOURCE_STATE_COPY_DEST),noise=tex(256,1,DXGI_FORMAT_R32G32B32A32_FLOAT,false,D3D12_RESOURCE_STATE_COPY_DEST),out=tex(W,1,DXGI_FORMAT_R16_FLOAT,true,D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
  UINT64 pitch=W*2,rowp=(pitch+255)&~255ull;auto rb=buf(rowp*W,D3D12_HEAP_TYPE_READBACK,D3D12_RESOURCE_STATE_COPY_DEST);
  struct Tot{UINT64 n=0,nz=0,diff=0,ulp1=0;double worst=0;};vector<Tot> tot(ps.size());std::map<int,int> kinds;UINT64 beyond=0;
  for(int seed=0;seed<64;seed++){
    std::mt19937 r(seed*7919+1);auto F=[&](float a,float z){return a+(z-a)*(float)(r()/4294967296.0);};auto I=[&](int n){return (int)(r()%n);};
    // the constants: the area, the cell, the size, the wave's numbers
    float amp=seed%4==0?0.f:F(0.01f,1.f);vector<UINT> cb(16384);auto sf=[&](int i,float x){memcpy(&cb[i],&x,4);};
    float ox=F(-50,50),oy=F(-50,50),cell=seed%3?0.125f:0.25f,shift=seed%2?cell*I(4):0;
    sf(0,ox);sf(1,oy);sf(2,ox+shift);sf(3,oy+shift);sf(4,ox+shift);sf(5,oy+shift);sf(6,cell);sf(7,cell);cb[8]=W;cb[9]=W;sf(10,F(0.9f,1.f));sf(11,F(0.05f,.5f));sf(12,F(0.9f,1.f));sf(13,seed%5==0?-1.f:F(0.05f,2.f));for(int i=14;i<64;i++)sf(i,F(-2,2));
    vector<UINT> cb0(64);vector<UINT> cg(16384);for(auto&x:cg){float f=F(-1,1);memcpy(&x,&f,4);}float tm=F(0,3000);memcpy(&cg[9],&tm,4);float dt=F(0.01f,0.05f);memcpy(&cg[17],&dt,4);
    // shapes: 112 bytes each, floats but for the kinds and flags; the lists that name them
    const int N=256;vector<UINT> it(N*28),li(N*4),hd4(64*4);float span=cell*W;
    for(int i=0;i<N;i++){float cx=ox+F(0,span),cy=oy+F(0,span),ra=F(.5f,span*.3f);for(int k=0;k<28;k++){float f=F(-2,2);memcpy(&it[i*28+k],&f,4);}auto S=[&](int k,float f){memcpy(&it[i*28+k],&f,4);};
      S(0,F(-3,3));S(1,F(-3,3));S(2,F(-1,1));S(4,cx);S(5,cy);S(6,cx+F(-ra,ra));S(7,cy+F(-ra,ra));it[i*28+10]=I(13);S(14,F(-10,10));S(16,ra);S(17,F(.1f,ra));it[i*28+18]=I(16);it[i*28+19]=I(16);S(20,F(.1f,5));S(23,F(0,2));kinds[it[i*28+10]]++;}
    for(auto&x:li)x=I(4)?I(N):0xffffffff;for(int i=0;i<64;i++){hd4[i*4]=I(8)?1:0;hd4[i*4+1]=1+I(6);hd4[i*4+2]=I(8)?I(N-8):0xffffffff;hd4[i*4+3]=I(4);}
    vector<float> h1(W*W),h2(W*W),nz(256*256*4);vector<UINT> fl(W*W);float a=F(.01f,.2f),bb=F(.01f,.2f);for(UINT y=0;y<W;y++)for(UINT x=0;x<W;x++){h1[y*W+x]=amp*(sinf(x*a)*cosf(y*bb)+F(-.1f,.1f));h2[y*W+x]=amp*(sinf(x*a+.1f)*cosf(y*bb)+F(-.1f,.1f));UINT o=((y/64)*7+(x/64)+seed)%64;fl[y*W+x]=(I(16)?4:0)|I(4)|(o<<16);}for(auto&x:nz)x=F(-1,1);
    vector<ComPtr<ID3D12Resource>> keep;auto put=[&](ID3D12Resource*t,const void*p,UINT w,UINT bpp){auto u=up(p,(UINT64)w*w*bpp);keep.push_back(u);D3D12_TEXTURE_COPY_LOCATION d{t,D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX},s{u.Get(),D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT};s.PlacedFootprint={0,{t->GetDesc().Format,w,w,1,w*bpp}};cl->CopyTextureRegion(&d,0,0,0,&s,nullptr);};
    auto bar=[&](std::initializer_list<ID3D12Resource*> l,D3D12_RESOURCE_STATES x,D3D12_RESOURCE_STATES y){vector<D3D12_RESOURCE_BARRIER> z;for(auto p:l){D3D12_RESOURCE_BARRIER m{};m.Transition={p,D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,x,y};z.push_back(m);}cl->ResourceBarrier((UINT)z.size(),z.data());};
    const auto SR=D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,CD=D3D12_RESOURCE_STATE_COPY_DEST;
    if(seed)bar({prev.Get(),prev2.Get(),flag.Get(),noise.Get()},SR,CD);
    put(prev.Get(),h1.data(),W,4);put(prev2.Get(),h2.data(),W,4);put(flag.Get(),fl.data(),W,4);put(noise.Get(),nz.data(),256,16);bar({prev.Get(),prev2.Get(),flag.Get(),noise.Get()},CD,SR);
    auto ui=up(it.data(),it.size()*4),ul=up(li.data(),li.size()*4),uh=up(hd4.data(),hd4.size()*4),c0=up(cb0.data(),256),c1=up(cb.data(),65536),c2=up(cg.data(),65536);
    auto H=[&](int i){auto h=heap->GetCPUDescriptorHandleForHeapStart();h.ptr+=(SIZE_T)i*inc;return h;};
    auto raw=[&](int i,ID3D12Resource*p,UINT n){D3D12_SHADER_RESOURCE_VIEW_DESC s{DXGI_FORMAT_R32_TYPELESS,D3D12_SRV_DIMENSION_BUFFER,D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING};s.Buffer={0,n,0,D3D12_BUFFER_SRV_FLAG_RAW};dev->CreateShaderResourceView(p,&s,H(i));};
    raw(0,ui.Get(),N*28);raw(1,ul.Get(),N*4);raw(2,uh.Get(),256);D3D12_SHADER_RESOURCE_VIEW_DESC ar{DXGI_FORMAT_R32G32B32A32_FLOAT,D3D12_SRV_DIMENSION_TEXTURE2DARRAY,D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING};ar.Texture2DArray={0,1,0,1,0,0};dev->CreateShaderResourceView(noise.Get(),&ar,H(3));dev->CreateShaderResourceView(prev.Get(),nullptr,H(4));dev->CreateShaderResourceView(prev2.Get(),nullptr,H(5));dev->CreateShaderResourceView(flag.Get(),nullptr,H(6));dev->CreateUnorderedAccessView(out.Get(),nullptr,nullptr,H(7));
    run();vector<UINT16> ref;
    for(size_t p=0;p<ps.size();p++){
      ID3D12DescriptorHeap*hp=heap.Get();cl->SetDescriptorHeaps(1,&hp);cl->SetComputeRootSignature(rs.Get());cl->SetPipelineState(ps[p].Get());cl->SetComputeRootConstantBufferView(0,c0->GetGPUVirtualAddress());cl->SetComputeRootConstantBufferView(1,c1->GetGPUVirtualAddress());cl->SetComputeRootConstantBufferView(2,c2->GetGPUVirtualAddress());cl->SetComputeRootDescriptorTable(3,heap->GetGPUDescriptorHandleForHeapStart());
      cl->Dispatch(W/16,W/16,1);bar({out.Get()},D3D12_RESOURCE_STATE_UNORDERED_ACCESS,D3D12_RESOURCE_STATE_COPY_SOURCE);
      D3D12_TEXTURE_COPY_LOCATION s{out.Get(),D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX},d{rb.Get(),D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT};d.PlacedFootprint={0,{DXGI_FORMAT_R16_FLOAT,W,W,1,(UINT)rowp}};cl->CopyTextureRegion(&d,0,0,0,&s,nullptr);bar({out.Get()},D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_UNORDERED_ACCESS);run();
      char*m;D3D12_RANGE rr{0,(SIZE_T)(rowp*W)};CK(rb->Map(0,&rr,(void**)&m));vector<UINT16> o(W*W);for(UINT y=0;y<W;y++)memcpy(&o[y*W],m+y*rowp,W*2);rb->Unmap(0,nullptr);
      auto hf=[](UINT16 h){int e=(h>>10)&31,f=h&1023;double x=e?std::ldexp(1.0+f/1024.0,e-15):std::ldexp(f/1024.0,-14);if(e==31)x=f?NAN:INFINITY;return h>>15?-x:x;};
      if(!p){ref=o;for(size_t i=0;i<o.size();i++){int y=(int)(i/W),x=(int)(i%W);if(fl[i]&4){auto pl=hf(o[i]);if(std::isfinite(pl)&&fabs(pl)>amp*3)beyond++;}(void)x;(void)y;}}
      Tot&t=tot[p];for(size_t i=0;i<o.size();i++){t.n++;double x=hf(ref[i]),y=hf(o[i]);if(o[i]&0x7fff)t.nz++;if(o[i]!=ref[i]&&!(std::isnan(x)&&std::isnan(y))){t.diff++;int u=abs((int)o[i]-(int)ref[i]);if(u<=1)t.ulp1++;else if(std::isfinite(x)&&std::isfinite(y))t.worst=std::max(t.worst,fabs(x-y)/std::max(1e-3,fabs(x)));else t.worst=INFINITY;}}
    }
  }
  printf("shapes' marks beyond the wave itself: %llu points of the reference\n",(unsigned long long)beyond);
  for(size_t p=0;p<ps.size();p++)printf("%s: %llu points, %.1f%% not zero, %llu differ from the reference (%llu of them by the last bit), worst other relative difference %.3g\n",v[p+1],(unsigned long long)tot[p].n,100.0*tot[p].nz/tot[p].n,(unsigned long long)tot[p].diff,(unsigned long long)tot[p].ulp1,tot[p].worst);
}
