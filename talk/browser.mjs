// Optional authoring UI for the Z3R0 playground. No prompt, code or voice
// is sent to a generation service. Do not fall back to server dictation.
const $ = id => document.getElementById(id)
const t = (en, de) => document.documentElement.lang === 'de' ? de : en
const enc = new TextEncoder(), dec = new TextDecoder()
let pending
function writer() {
  if (!pending) pending = fetch('./_z3r0-learn/conversation.wasm?v=0effca26a2f1')
    .then(r => {if(!r.ok) throw Error(); return r.arrayBuffer()})
    .then(bytes => WebAssembly.instantiate(bytes))
    .then(({instance})=>instance.exports)
    .catch(err => {pending=undefined; throw err})
  return pending
}

async function compose(request, current) {
  const engine = await writer()
  const bytes = enc.encode(request)
  engine.reset()
  for (const b of bytes) engine.push(b)
  for (const b of enc.encode(current)) engine.push(b)
  const size=engine.write_code(bytes.length)
  const buffer=new Uint8Array(Math.abs(size))
  for(let i=0;i<buffer.length;i++)buffer[i]=engine.read(i)
  return {ok:size>0,text:dec.decode(buffer)}
}

const rules = [
  'Write an editable beginner Z3R0 text program for a child. Output only a complete script, no Markdown or explanation.',
  'Update the current program for follow-ups. For anything unsupported, output only UNSUPPORTED.',
  'One command per line. Use print "text" or print expression. Do not join text and numbers. No imports, APIs, input, games with interaction, graphics or random numbers.',
  'Use variables like score = 2 and score = score + 1. Use + - * / % and decimal literals like 1.25. Division of two whole numbers drops the fraction.',
  'Compare with ==, !=, >, >=, <, <=. Use and, or, not. Blocks end with end. Use small repeat loops only. No while or recursion.',
  'Function definitions go first. No types, fn, semicolons or braces.',
  'Example:\nfunction double(n)\n  return n * 2\nend\nscore = 1\nrepeat 3 times\n  score = double(score)\nend\nif score >= 5 then\n  print "You win!"\nelse\n  print score\nend'
].join('\n')
const modelOptions = () => ({
  expectedInputs:[{type:'text',languages:t(['en'],['en','de'])}],
  expectedOutputs:[{type:'text',languages:['en']}]
})

async function localModel(request, current, signal) {
  const options=modelOptions()
  if(await LanguageModel.availability(options)!=='available'||signal.aborted) throw Error()
  const session = await LanguageModel.create({...options,signal,initialPrompts:[{role:'system',content:rules}]})
  try {
    const answer = await session.prompt(JSON.stringify({current,request}),{signal})
    const code = answer.trim().replace(/^```(?:z3r0|z0|text)?\s*\n/i,'').replace(/\n```$/,'').trim()
    return {ok:!!code && code!=='UNSUPPORTED' && !/\bwhile\b/i.test(code),text:code}
  } finally { session.destroy() }
}

export function install({editor, active, preview, apply}) {
  const prompt=$('talkPrompt'), status=$('talkStatus'), send=$('talkWrite'), mic=$('talkMic')
  const undo=$('talkUndo'), opt=$('talkAI')
  const history=[]
  let controller, speech, last='', revision=0, started=false
  function tell(text, error=false){
    status.textContent=text
    status.dataset.error=String(error)
  }
  function stop(){
    revision++
    controller?.abort()
    controller=undefined
    if(speech){const s=speech;speech=undefined;s.abort()}
    mic.setAttribute('aria-pressed','false')
    send.disabled=false
    undo.disabled=!history.length
  }
  function hint(){
    if(!active())return
    const follow = editor.value.includes('repeat ') ? t('Make it five times instead','Wiederhole es fünf Mal') :
      editor.value.startsWith('number =') ? t('Start at 8 instead','Starte bei 8') :
      t('Then say “Done!”','Dann sag „Fertig!“')
    prompt.placeholder = last ? follow : t('Say Hello three times','Sag Hallo dreimal')
    tell(last ? t('You asked “','Deine Idee „')+last+t('”','“') :
      '')
    undo.disabled=!history.length
  }
  async function submit(idea, fresh=false, demo=false) {
    if(!active())return
    const request=idea.trim()
    if(!request){prompt.focus();tell(t('Type an idea first.','Schreib zuerst eine Idee.'),true);return}
    stop()
    const ticket=revision, previous=editor.value, before=prompt.value
    const current=fresh?'':previous
    controller=new AbortController()
    const task=controller, {signal}=task
    const valid=()=>active()&&revision===ticket&&editor.value===previous&&prompt.value===before
    send.disabled=true
    tell(t('Writing your program…','Dein Programm entsteht…'))
    const help=t('Try “Count from 1 to 5” or “Say Hi twice”.','Versuche „Zähle von 1 bis 5“ oder „Sag Hallo zweimal“.')
    let timer
    try {
      if(enc.encode(request).length>1024 || enc.encode(current).length>4096) {
        tell(t('Try fewer words or a shorter program.','Versuche weniger Wörter oder ein kürzeres Programm.'),true)
        return
      }
      let candidate=await compose(request,current)
      if(!valid())return
      let usedModel=false
      if(!candidate.ok && opt.checked && !$('talkAIToggle').hidden) {
        usedModel=true
        tell(t('Asking your browser’s local model…','Das lokale Modell deines Browsers arbeitet…'))
        timer=setTimeout(()=>task.abort(),20000)
        candidate=await localModel(request,current,signal)
      }
      if(!valid())return
      if(!candidate.ok){
        tell(usedModel?help:t(candidate.text,help),true)
        return
      }
      // The normal bounded script interpreter rejects native entry points,
      // unknown calls, invalid types, too much output and runaway loops.
      const result=await preview(candidate.text)
      if(!valid())return
      if(result.error) {
        tell(t('I kept your code. ','Dein Code bleibt erhalten. ')+(usedModel?help:result.text),true)
        return
      }
      if(!demo && previous!==candidate.text) {
        history.push({src:previous,request:last})
        if(history.length>20)history.shift()
      }
      last=request
      apply(candidate.text)
      prompt.value=demo?request:''
      hint()
      if(demo)tell('')
      if(usedModel)tell(t('Draft by your browser’s AI. Check the code before saving.','Entwurf der Browser-KI. Prüfe ihn vor dem Speichern.'))
    }catch{
      if(valid())tell(t('I couldn’t write that yet. Your code is safe. ','Das hat noch nicht geklappt. Dein Code ist noch da. ')+help,true)
    }finally{
      clearTimeout(timer)
      if(revision===ticket){send.disabled=false;undo.disabled=!history.length;controller=undefined}
    }
  }
  function restore(){
    stop()
    const prev=history.pop()
    if(prev){last=prev.request;apply(prev.src);prompt.value='';hint()}
  }
  function reset(){
    stop()
    if(editor.value){history.push({src:editor.value,request:last});if(history.length>20)history.shift()}
    last=''
    prompt.value=''
    apply('')
    hint()
  }
  prompt.addEventListener('focus',()=>{
    if(prompt.value===last && !history.length)prompt.select()
  })
  $('talkForm').onsubmit=e=>{
    e.preventDefault()
    if(/^(undo|zurück|rückgängig)$/i.test(prompt.value.trim()))restore()
    else submit(prompt.value)
  }
  prompt.onkeydown=e=>{
    if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing) {e.preventDefault();if(!send.disabled)$('talkForm').requestSubmit()}
    if(e.key==='Escape'){stop();hint()}
  }
  prompt.oninput=()=>{if(controller||speech){stop();hint()}}
  editor.addEventListener('input',()=>{if(active()){stop();last='';hint()}})
  undo.onclick=restore
  const ideas=[
    ['Count down from five to one and say Go!','Zähle von fünf bis eins und sage Los!'],
    ['Draw a triangle with five rows','Zeichne ein Dreieck mit fünf Zeilen'],
    ['How much are 3 scoops at 1.25 each?','Was ist 1,25 mal 3?'],
    ['Set score to 6. Add 4 to score. If score is at least 10 say You win! else say Try again.','Setze Punkte auf 6. Addiere 4 zu Punkte. Wenn Punkte mindestens 10 sind, sage Gewonnen! sonst sage Noch einmal.']
  ]
  for (const b of document.querySelectorAll('[data-idea]')){
    b.onclick=()=>{
      const example=t(...ideas[Number(b.dataset.idea)])
      prompt.value=example
      submit(example,true)
    }
  }
  const Speech=window.SpeechRecognition||window.webkitSpeechRecognition
  const lang=()=>t('en-US','de-DE')
  async function enter(){
    stop()
    mic.hidden=true
    $('talkAIToggle').hidden=true
    opt.checked=false
    hint()
    if(!started && !editor.value && !prompt.value) {
      started=true
      prompt.value=t('Say Hello three times','Sag Hallo dreimal')
      submit(prompt.value,true,true)
    }
    const ticket=revision
    if(Speech && 'processLocally' in Speech.prototype && typeof Speech.available==='function') {
      Speech.available({langs:[lang()],processLocally:true}).then(state=>{
        if(active()&&state==='available'&&revision===ticket)mic.hidden=false
      }).catch(()=>{})
    }
    if(window.LanguageModel?.availability) {
      try {
        const available=await LanguageModel.availability(modelOptions())
        if(active()&&available==='available'&&revision===ticket)$('talkAIToggle').hidden=false
      } catch {}
    }
  }
  mic.onclick=()=>{
    if(speech){stop();hint();return}
    stop()
    const s=new Speech()
    speech=s
    s.processLocally=true
    s.lang=lang()
    s.continuous=false
    s.interimResults=false
    s.onresult=e=>{
      if(s!==speech || !active())return
      prompt.value=e.results[0][0].transcript
      tell(t('Check your words, then press Write code.','Prüfe den Text und drücke Code schreiben.'))
      prompt.focus()
    }
    s.onerror=()=>{if(s===speech)tell(t('Please type your idea instead.','Bitte tippe deine Idee ein.'),true)}
    s.onend=()=>{if(s===speech){speech=undefined;mic.setAttribute('aria-pressed','false')}}
    try{
      if(!s.processLocally)throw Error()
      s.start()
      mic.setAttribute('aria-pressed','true')
      tell(t('Listening on this device. Press the mic again to stop.','Ich höre lokal zu. Tippe zum Stoppen auf das Mikrofon.'))
    }catch{speech=undefined;mic.hidden=true;hint()}
  }
  window.addEventListener('pagehide',stop)
  document.addEventListener('visibilitychange',()=>{if(document.hidden && speech){stop();hint()}})
  return {enter,stop,reset}
}
