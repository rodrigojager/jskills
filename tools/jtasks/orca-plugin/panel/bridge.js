'use strict';
// The only Orca-specific renderer code. The generated shared/ files are canonical web assets.
(() => {
  // State colors follow the live Orca theme: a light background selects the darker green and orange.
  function syncTone() {
    const rgb=(getComputedStyle(document.body).backgroundColor.match(/\d+(\.\d+)?/g) || []).slice(0,3).map(Number);
    if(rgb.length!==3)return;
    const tone=(0.2126*rgb[0]+0.7152*rgb[1]+0.0722*rgb[2])/255>0.5 ? 'light' : 'dark';
    if(document.documentElement.dataset.tone!==tone)document.documentElement.dataset.tone=tone;
  }
  // The board in the browser has no Orca theme of its own: the sidebar hands over the tokens it sees.
  const themeTokens=['background','foreground','card','card-foreground','popover','popover-foreground','secondary','secondary-foreground','muted','muted-foreground','primary','primary-foreground','accent','accent-foreground','destructive','border','input','ring','radius','font-sans','font-mono'];
  function orcaTheme(){const style=getComputedStyle(document.documentElement),theme={};for(const name of themeTokens){const value=style.getPropertyValue(`--orca-${name}`).trim();if(value)theme[name]=value;}return theme;}
  let sentTheme='';
  function shareTheme(){
    if(document.documentElement.dataset.host==='board' || !window.orca?.plugin)return;
    const theme=orcaTheme(),text=JSON.stringify(theme);
    if(text===sentTheme || text==='{}')return;
    sentTheme=text;window.orca.plugin.request('board.theme',{theme},{timeoutMs:5000}).catch(()=>{sentTheme='';});
  }
  document.addEventListener('DOMContentLoaded',()=>{syncTone();shareTheme();});setInterval(()=>{syncTone();shareTheme();},2000);
  let api, context=null, revision=0;
  const main=document.querySelector('main'), run=document.querySelector('#run');
  let updateOffer=null,updateBusy=false;
  const updateStatus=document.querySelector('#updates-status'),checkButton=document.querySelector('#check-updates'),applyButton=document.querySelector('#apply-update'),approval=document.querySelector('#update-approval');
  async function checkUpdates(automatic=false) {
    if(updateBusy)return;updateBusy=true;checkButton.disabled=true;applyButton.disabled=true;
    if(!automatic)updateStatus.textContent='Checking stable releases…';
    try{
      updateOffer=await window.orca.plugin.request('updates.check',{automatic},{timeoutMs:65000});
      approval.hidden=true;
      if(updateOffer.state==='checked'){
        const native=updateOffer.cli;
        updateStatus.textContent=updateOffer.message || (updateOffer.available?`Version ${updateOffer.latest} is available (installed ${updateOffer.current}).`:`Plugin ${updateOffer.current} is up to date.`);
        if(native?.latest_version)updateStatus.textContent+=` CLI ${native.current_version}; latest ${native.latest_version}.`;
        else if(native?.error)updateStatus.textContent+=` CLI check: ${native.error}`;
        document.querySelector('#updates-label').textContent=updateOffer.available?'Update available':'Updates';
      }else updateStatus.textContent=updateOffer.message || 'Update status unavailable.';
      applyButton.hidden=!updateOffer.available;
    }catch(error){updateOffer=null;applyButton.hidden=true;updateStatus.textContent=`Could not check updates: ${error.message}`;}
    finally{updateBusy=false;checkButton.disabled=false;applyButton.disabled=false;}
  }
  async function applyUpdate() {
    if(updateBusy)return;
    // A cached notice must be revalidated in this worker before any installation.
    if(!updateOffer?.token)await checkUpdates();
    if(!updateOffer?.token || !updateOffer.available)return;
    updateBusy=true;checkButton.disabled=true;applyButton.disabled=true;
    updateStatus.textContent='Preparing the verified update. Orca may reload this panel…';
    try{
      const result=await window.orca.plugin.request('updates.apply',{token:updateOffer.token},{timeoutMs:300000});
      if(result.state==='approval_required'){
        updateStatus.textContent='Orca requires approval before applying this package. Review its exact command below.';
        approval.textContent=result.message;approval.hidden=false;document.querySelector('#updates').open=true;
      }else{updateStatus.textContent=result.message;applyButton.hidden=true;updateOffer=null;}
    }catch(error){updateStatus.textContent=`Update not applied: ${error.message}`;}
    finally{updateBusy=false;checkButton.disabled=false;applyButton.disabled=false;}
  }
  // Cleaning removes a completed run's recorded history through `jtasks clean`; the worker holds the exact preview.
  const cleanButton=document.querySelector('#clean-run');
  const megabytes=bytes=>bytes>=1048576?`${(bytes/1048576).toFixed(1)} MB`:`${Math.max(1,Math.round(bytes/1024))} KB`;
  function cleanDialog(){
    const selected=context;if(!selected?.run || !selected.key)return;
    const ticket=revision,dialog=node('dialog','dialog'),title=node('h3',undefined,`Clean run ${selected.run}?`);
    const body=node('p',undefined,'Preparing the cleanup preview…'),facts=node('div','clean-facts'),problem=node('p','dialog-error');
    facts.hidden=true;problem.hidden=true;
    const actions=node('div','dialog-actions'),cancel=node('button',undefined,'Cancel'),confirm=node('button','danger','Remove run');
    cancel.type=confirm.type='button';confirm.disabled=true;actions.append(cancel,confirm);
    dialog.append(title,body,facts,problem,actions);document.body.append(dialog);
    dialog.addEventListener('close',()=>dialog.remove());cancel.onclick=()=>dialog.close();
    const fail=e=>{problem.textContent=e.message;problem.hidden=false;};
    let token=null;
    dialog.showModal();
    window.orca.plugin.request('run.clean.preview',{run:selected.run,key:selected.key},{timeoutMs:130000}).then(preview=>{
      if(!dialog.open || ticket!==revision)return;
      if(preview.state!=='ready'){body.textContent='jtasks refuses to clean this run now.';fail(new Error(preview.blockers?.join('; ') || 'The run has cleanup blockers.'));return;}
      token=preview.token;
      body.textContent='This permanently deletes the run\'s recorded history from this project. Tasks, logs and attempt output of this run can no longer be read. The shared database, settings and other runs stay.';
      facts.replaceChildren(node('strong',undefined,`${preview.files} files`),document.createTextNode(` · ${megabytes(preview.bytes)} of run output`));facts.hidden=false;
      confirm.disabled=false;confirm.focus();
    }).catch(fail);
    confirm.onclick=async()=>{
      if(!token)return;confirm.disabled=true;cancel.disabled=true;confirm.textContent='Removing…';problem.hidden=true;
      try{
        const result=await window.orca.plugin.request('run.clean.apply',{run:selected.run,key:selected.key,token},{timeoutMs:310000});
        dialog.close();await connect();document.querySelector('#connection').textContent=result.message;
      }catch(e){token=null;cancel.disabled=false;confirm.textContent='Remove run';fail(e);}
    };
  }
  cleanButton.onclick=cleanDialog;
  function reset(){revision++;context=null;window.jtasksTransport.ready=false;api?.reset();document.querySelector('#run-label').hidden=true;cleanButton.hidden=true;document.querySelector('#workspace').textContent='Current project';document.querySelector('#cli').textContent='';}
  function node(tag,className,text){const n=document.createElement(tag);if(className)n.className=className;if(text!==undefined)n.textContent=text;return n;}
  // Placeholder shaped like the dashboard card, so the first render replaces it without a layout jump.
  function loading(text){
    const card=node('section','project-panel panel-skeleton');card.setAttribute('aria-busy','true');card.setAttribute('aria-labelledby','skeleton-status');
    const bar=(width,extra='')=>{const b=node('span',`sk ${extra}`.trim());b.style.width=width;return b;};
    const heading=node('div','sk-heading');heading.append(bar('22%','sk-eyebrow'),bar('58%','sk-title'),bar('34%','sk-line'));
    const progress=node('div','sk-progress');
    const top=node('div','sk-row');top.append(bar('26%','sk-line'),bar('18%','sk-line'));
    const line=node('div','sk-row');line.append(bar('auto','sk-track'),bar('44px','sk-number'));
    const legend=node('div','sk-row sk-legend');legend.append(bar('52px','sk-dot'),bar('58px','sk-dot'),bar('50px','sk-dot'));
    progress.append(top,line,legend);
    const tabs=node('div','sk-tabs');tabs.append(bar('44px','sk-line'),bar('58px','sk-line'),bar('40px','sk-line'));
    const rows=node('div','sk-list');
    for(const width of ['64%','48%','72%','56%']){const row=node('div','sk-task');const copy=node('div','sk-copy');copy.append(bar('34px','sk-id'),bar(width,'sk-line'));row.append(bar('15px','sk-icon'),copy,bar('32px','sk-id'));rows.append(row);}
    const status=node('p','sk-status');status.id='skeleton-status';status.setAttribute('role','status');status.append(node('span','sk-spinner'),node('span','sk-status-text',text));
    for(const part of [heading,progress,tabs,rows])part.setAttribute('aria-hidden','true');
    card.append(heading,progress,status,tabs,rows);main.replaceChildren(card);
  }
  function loadingText(text){const label=main.querySelector('.sk-status-text');if(label)label.textContent=text;}
  const icons={
    folder:'M3 7.5A1.5 1.5 0 0 1 4.5 6h4l2 2h9A1.5 1.5 0 0 1 21 9.5v8a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 17.5z',
    list:'M9 7h11M9 12h11M9 17h11M4.5 7h.01M4.5 12h.01M4.5 17h.01',
    plus:'M12 5v14M5 12h14',
    cloud:'M7 18a4 4 0 0 1-.6-7.96A5.5 5.5 0 0 1 17 8.5a4.5 4.5 0 0 1 .5 9.5zM4 4l16 16',
    alert:'M12 8v5M12 16.5h.01M10.3 3.9 2.6 17.2A2 2 0 0 0 4.3 20h15.4a2 2 0 0 0 1.7-2.8L13.7 3.9a2 2 0 0 0-3.4 0z',
  };
  const notices={
    no_context:{icon:'folder',title:'No project open',hint:'This panel follows the active Orca workspace.'},
    unsupported_remote:{icon:'cloud',title:'Remote project'},
    no_runs:{icon:'plus',title:'No runs in this project yet',hint:'Import a plan with the CLI, then refresh this panel.',command:'jtasks import plan.json --run <name>'},
    select_run:{icon:'list',title:'Choose a run'},
    error:{icon:'alert',title:'Could not read this project',tone:'bad',retry:true},
    bridge:{icon:'alert',title:'Orca bridge unavailable',tone:'bad'},
  };
  function notice(kind,detail,data={}){
    const spec=notices[kind] || notices.error;
    const card=node('section',`project-panel panel-notice${spec.tone?` is-${spec.tone}`:''}`);card.setAttribute('aria-labelledby','notice-title');
    const glyph=node('span','notice-glyph');glyph.setAttribute('aria-hidden','true');
    glyph.innerHTML=`<svg viewBox="0 0 24 24"><path d="${icons[spec.icon]}"/></svg>`;
    const eyebrow=node('p','eyebrow',(data.workspace || 'jtasks').toUpperCase());
    const title=node('h2',undefined,spec.title);title.id='notice-title';
    card.append(glyph,eyebrow,title);
    if(detail)card.append(node('p','notice-detail',detail));
    if(spec.hint)card.append(node('p','notice-hint',spec.hint));
    if(spec.command)card.append(node('code','notice-command',spec.command));
    if(kind==='select_run' && data.runs?.length){
      const list=node('ul','run-choices');list.setAttribute('aria-label','Runs in this project');
      for(const item of data.runs){
        const button=node('button','run-choice');button.type='button';button.onclick=()=>connect(item.run);
        button.append(node('span','run-name',item.run));
        if(item.current===true)button.append(node('span','count-pill','current'));
        const chevron=node('span','run-chevron','›');chevron.setAttribute('aria-hidden','true');button.append(chevron);
        const entry=node('li');entry.append(button);list.append(entry);
      }
      card.append(list);
    }
    if(kind!=='select_run' && kind!=='bridge'){
      const actions=node('div','notice-actions'),retry=node('button',undefined,spec.retry?'Try again':'Refresh');
      retry.type='button';retry.onclick=()=>connect(context?.run);actions.append(retry);card.append(actions);
    }
    main.replaceChildren(card);
  }
  async function connect(selected) {
    reset();const ticket=revision;
    loading('Preparing native CLI and reading your project…');
    try {
      const data=await window.orca.plugin.request('context',selected?{run:selected}:{},{timeoutMs:60000});
      if(ticket!==revision)return;
      context=data;document.querySelector('#workspace').textContent=data.workspace || 'Current project';
      run.replaceChildren();
      if(data.runs?.length){
        const placeholder=document.createElement('option');placeholder.textContent='Select a run…';placeholder.value='';placeholder.disabled=true;run.append(placeholder);
        for(const item of data.runs){const option=document.createElement('option');option.value=item.run;option.textContent=item.run;run.append(option);}
        run.value=data.run || '';document.querySelector('#run-label').hidden=false;
      }
      if(data.cli)document.querySelector('#cli').textContent=`Native CLI ${data.cli.version} · ${data.cli.source}\n${data.cli.executable}`;
      if(data.state!=='ready'){
        notice(data.state,data.message || 'Project state is unavailable.',data);document.querySelector('#connection').textContent='No task snapshot loaded';return;
      }
      const entry=data.runs?.find(r=>r.run===data.run);
      cleanButton.hidden=document.documentElement.dataset.host==='board' || !(entry?.state==='completed' && entry.controller!=='live');
      // Task and output links always belong to the newly selected context.
      loadingText(`Reading ${data.run}…`);
      history.replaceState(null,'','#overview');window.jtasksTransport.ready=true;await api.refresh();
    }catch(e){if(ticket===revision){notice('error',e.message);document.querySelector('#connection').textContent='Use Refresh to retry';}}
  }
  window.jtasksTransport={
    ready:false,
    actions:{
      stop:()=>runAction('run.stop'),
      continue:()=>runAction('run.continue'),
      agentsList:()=>runAction('agents.list'),
      agentsChoices:(executor,refresh)=>runAction('agents.choices',{executor,refresh:!!refresh}),
      agentsSet:change=>runAction('agents.set',change),
    },
    async read(view,fields){
      const ticket=revision, key=context?.key;
      if(!key)throw new Error('Select a local project run');
      let data;
      try{data=await window.orca.plugin.request('read',{key,view,fields},{timeoutMs:12000});}
      catch(e){if(e.code==='conflict' && ticket===revision)connect();throw e;}
      if(ticket!==revision)throw new Error('Project changed');return data;
    },
    attach(renderer){
      api=renderer;
      document.querySelector('#refresh').onclick=()=>connect(context?.run);
      run.onchange=()=>connect(run.value);
      if(!window.orca?.plugin){notice('bridge','Open this panel inside Orca.');return;}
      checkButton.onclick=()=>checkUpdates();applyButton.onclick=applyUpdate;
      const boardButton=document.querySelector('#open-board');
      boardButton.onclick=async()=>{
        const connection=document.querySelector('#connection'),previous=connection.textContent;let shown;boardButton.disabled=true;
        try{shown=(await window.orca.plugin.request('board.open',{theme:orcaTheme()},{timeoutMs:30000})).message;}
        catch(e){shown=`Could not open all projects: ${e.message}`;}
        finally{boardButton.disabled=false;connection.textContent=shown;setTimeout(()=>{if(connection.textContent===shown)connection.textContent=previous;},4000);}
      };
      checkUpdates(true);
      window.orca.plugin.on('context.changed',()=>connect());
      connect();
    }
  };
  async function runAction(method,fields={}){
    const ticket=revision, selected=context;
    if(!selected?.key)throw new Error('Select a local project run');
    const payload={...fields,key:selected.key,run:selected.run};
    const result=await window.orca.plugin.request(method,payload,{timeoutMs:15000});
    if(ticket!==revision)throw new Error('Project changed');
    return result;
  }
})();
