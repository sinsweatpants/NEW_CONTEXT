طبيق يحوِّل أي مدخل خام وغير مهيكل من المستخدم إلى سياق هندسي موجَّه يُغذّي نموذج ذكاء اصطناعي ليُنتج أفضل مخرجات ممكنة بشكل ثابت وقابل للاختبار.

1) الهدف والنطاق

الهدف: تحويل نصوص المستخدم الخام (غير الواضحة/المبتورة/المتداخلة) إلى “حزمة توجيه هندسية” (Engineered Context Package) تتضمن: نية المهمة، المواصفات، القيود، تنسيق الإخراج، المعايير، مصادر المعرفة، وخطة التنفيذ، مع آلية تحقق قبل تمريرها للنموذج.

النطاق: عام وعابر للمجالات (ترجمة/تلخيص/تحليل/برمجة/تصميم/سرد…)، مع وحدات تخصصية (Domain Packs) تُفعَّل عند اكتشاف المجال.

2) نواتج النظام (Deliverables)

EC-JSON: تمثيل مُهيكل للسياق الهندسي.

Prompt-Contract: عقد توجيه صلب للنموذج (قابل للتبديل بين مزودين).

Rubric & Checks: معايير جودة وفحوص قبول آلية (Gate-0).

Assumptions Ledger: سجل افتراضات صريح عندما تكون المدخلات ناقصة، مع منطق افتراضي رشيد دون الرجوع للمستخدم.

Execution Plan: خطة أدوات/استدعاءات (عند الحاجة).

3) خط الأنابيب (Pipeline)

P0. الالتقاط والتهيئة

كشف اللغة، توحيد الترميز، تنظيف ترميزات وروابط ورؤوس بريدية.

اكتشاف بيانات حساسة واحترام سياسات الخصوصية (تنقيح اختياري).

P1. فهم النية والتصنيف

تصنيف المهمة (Task Type) وقطاع المجال (Domain) ومستوى الرسمية واللغة المستهدفة.

استخراج الأدوار (Persona/Role) والجمهور والغرض والمخرجات المتوقعة.

P2. الاستخلاص الدلالي

كيانّات (أسماء/تواريخ/أماكن/أكواد/مراجع)، متطلبات صريحة، قيود ضمنية، كلمات مفتاحية، مؤشرات أسلوب.

P3. تسوية الغموض دون حوار

إن وُجد نقص، تُنشأ افتراضات معقولة وفق قواميس افتراضية (Defaults Library) مرتّبة بالأولوية:
المجال ← نوع المهمة ← تفضيلات المستخدم المعروفة (لغة الإخراج العربية رسميًا افتراضيًا) ← أفضل الممارسات.

P4. ربط المعرفة (اختياري)

RAG: استدعاء مقتطفات موثوقة (مصادر داخلية/خارجية) أو رفض الربط إن لم تتوافر ثقة كافية، مع إدراج روابط/هوامش.

P5. تركيب المواصفات

صياغة مواصفات قابلة للاختبار:
المدخلات الرسمية، خطوات العمل عالية المستوى، قيود النمط والأسلوب، متطلبات الشكل النهائي (Schema/Format).

P6. اختيار قالب الإخراج

تحديد Output Schema الملائم (مقال/كود/خريطة طريق/تحليل/ترجمة…) مع حقول إلزامية وقياسات طول/هيكل.

P7. عقد التوجيه (Prompt-Contract)

بناء عقد يضم: الدور، الهدف، القيود، أسلوب التفكير غير المُفصح، شكل الإخراج فقط، قواعد عدم إظهار المذكرات الداخلية، والممنوعات.

P8. Rubric & Gate-0

توليد Rubric موضوعي بنقاط تحقق (قابلة للبرمجة) + اختبارات قَبول قصيرة (Acceptance Checks) على العينة المتوقعة من المخرجات.

P9. التجميع النهائي EC-JSON

تجميع كل ما سبق في حزمة واحدة EC-JSON + توقيع إصدار/بصمة (hash) لضمان التتبع.

P10. التقييم الذاتي (اختياري)

تشغيل مدقق داخلي (Validator) على EC-JSON: كمال الحقول، اتساق المنطق، عدم تضارب القيود، ووضوح معايير القبول.

4) مخطط البيانات (Schemas مختصرة)

4.1 UserInput

{
  "id": "uuid",
  "raw_text": "string",
  "attachments": [{"type": "url|file|img|pdf", "ref": "string"}],
  "locale_hint": "ar|en|…",
  "user_prefs": {"output_language": "ar", "formality": "formal"}
}


4.2 EngineeredContext (EC-JSON)

{
  "meta": {
    "version": "1.0.0",
    "created_at": "2025-08-13T20:00:00Z",
    "source_input_id": "uuid"
  },
  "task": {
    "type": "write|translate|analyze|code|plan|design|…",
    "domain": "general|literary|software|ux|legal|…",
    "goal": "string",
    "audience": "string",
    "role": "string"
  },
  "requirements": {
    "content_requirements": ["..."],
    "style_tone": {"language": "ar", "register": "formal", "notes": ["موضوعي", "مباشر"]},
    "constraints": ["دقة قبل البلاغة", "لا تفصح عن التفكير الداخلي"],
    "format": {
      "type": "markdown|json|code|doc",
      "schema_contract": "name-of-structure",
      "length_bounds": {"min_words": 600, "max_words": 900}
    },
    "citations_policy": {"required": false, "style": "numeric|footnote"}
  },
  "inputs": {
    "normalized_brief": "string",
    "key_entities": ["..."],
    "contextual_snippets": [{"title":"...","body":"...","source":"..."}]
  },
  "assumptions": ["..."],
  "acceptance_criteria": [
    {"id":"A1","desc":"يشمل مقدمة/جسم/خاتمة","test":"structure_presence"},
    {"id":"A2","desc":"عدد كلمات 600–900","test":"length_range"}
  ],
  "rubric": [
    {"kpi":"الملاءمة","weight":0.3},
    {"kpi":"الدقة/اللاتهلوس","weight":0.4},
    {"kpi":"الوضوح البنيوي","weight":0.2},
    {"kpi":"الأسلوب","weight":0.1}
  ],
  "llm_prompt_contract": {
    "system_role": "خبير ...",
    "instructions": ["اتبع القيود بدقة","لا تكشف المذكرات الداخلية"],
    "output_only": "التزم بالـ format.schema_contract"
  },
  "tooling_plan": {
    "rag": false,
    "tools": []
  }
}


4.3 عقود القوالب (Schema Contracts أمثلة)

article.v1: عنوان، ملخص، عناوين فرعية H2/H3، فقرات مدعمة، خاتمة.

code_snippet.v1: اللغة، ملف/دالة، متطلبات تشغيل، تعليقات سطرية، اختبارات بسيطة.

treatment.v1 (للسرد): Logline، Premise، World، Characters، Non-Linear Outline مختصر، Thematics.

5) سياسة الافتراضات (Assumptions)

عند نقص معلومات، يُملأ وفق مكتبة Defaults:
مثال: إن طلب المستخدم “عايز مقال عن الذكاء الاصطناعي” دون تفاصيل:

الجمهور: عام مثقف،

اللغة: عربية فصحى رسمية،

الطول: 800 كلمة ± 10%،

البنية: مقدمة/3 أقسام/خاتمة،

عدم الاستشهاد إلزاميًا ما لم تُذكر حقائق حساسة.

تُسجَّل الافتراضات في assumptions[] وتُحوَّل إلى بنود قابلة للاختبار في Gate-0 إن أمكن.

6) مُركِّب التوجيه (Prompt Assembler) — قالب عربي مختصر
[الدور]: أنت {role} تنجز مهمة {task.type} في مجال {task.domain} لتحقيق {task.goal} لجمهور {audience}.
[القيود العامة]: دقة قبل البلاغة. لا تكشف أي تفكير داخلي. لا تُظهر خطوات الاستنتاج. التزم بالحقول المطلوبة فقط.
[الأسلوب]: {style_tone.language}, {style_tone.register}. {style_tone.notes}
[المدخلات المصفّاة]: {inputs.normalized_brief}
[كيانات رئيسية]: {inputs.key_entities}
[الافتراضات]: {assumptions}
[شكل الإخراج الإلزامي]: {format.schema_contract} ضمن {format.type} وحدود الكلمات {length_bounds}.
[معايير القبول]: {acceptance_criteria} — تحقّق منها قبل الإخراج.
[التسليم]: أعِد النتيجة مطابقةً للـ {format.schema_contract} فقط.

7) Rubric & Gate-0 (تحقق آلي قبل الإرسال للنموذج/بعده)

StructureCheck: تحقق وجود كل الحقول المطلوبة في الـ schema.

LengthCheck: حد أدنى/أقصى.

ConstraintCheck: كلمات محظورة/التزام اللغة/عدم كشف التفكير.

DomainChecks: قواعد خاصة (مثلاً للكود: يمرّ lint + مثال تشغيل بسيط).

Score: يجمع أوزان rubric ويُرفض الإخراج تحت عتبة (مثلاً 0.8).

8) وحدات تخصصية (Domain Packs)

Literary Pack: يدعم Non-Linear Outline، شخصيات، ثيمات، Anchors/Reveals مختصرة.

Software Pack: لغات، إصدارات، أسلوب إخراج كود، قيود الأمن، اختبارات.

UX/Design Pack: Personas، Goals، قياسات UX، Deliverables (Wireframe spec…).

Legal/Edu/Business Packs حسب الحاجة.

9) واجهة برمجية (API مختصرة)

POST /engineer

{
  "raw_text": "اكتب لي مقالاً عن ...",
  "locale_hint": "ar",
  "preferences": {"output_language":"ar","formality":"formal"}
}


Response

{
  "ec_json": { ... }, 
  "quality": {"gate0_passed": true, "score": 0.89, "checks": ["Structure","Length","Constraints"]}
}


POST /execute (اختياري إذا كان النظام ينفّذ عبر LLM)

{"ec_json": { ... }, "model": "provider:model-name"}

10) مثال تشغيلي سريع

مدخل خام:
«عايز ملخص ذكي لكتاب “Thinking, Fast and Slow” مع مقارنة بكتاب “Noise”، وبالعربي.»

EC-JSON (مقتطف):

{
  "task": {"type":"analyze","domain":"general","goal":"تلخيص مقارن","audience":"قارئ عام واعٍ","role":"ناقد معرفي"},
  "requirements": {
    "style_tone":{"language":"ar","register":"formal","notes":["موضوعي","مباشر"]},
    "format":{"type":"markdown","schema_contract":"comparative_summary.v1","length_bounds":{"min_words":700,"max_words":900}},
    "constraints":["لا تكشف التفكير الداخلي","تجنّب الادعاءات غير المسندة"]
  },
  "inputs":{
    "normalized_brief":"تلخيص مركّز للكتابين مع إبراز الفروقات المنهجية والتطبيقية",
    "key_entities":["Daniel Kahneman","Thinking, Fast and Slow","Noise"]
  },
  "assumptions":["لن تُدرج اقتباسات نصية طويلة","لا حاجة لإحالات مرقّمة"],
  "acceptance_criteria":[
    {"id":"A1","desc":"قسم تمهيدي قصير","test":"has:intro"},
    {"id":"A2","desc":"جدول/فقرة مقارنة واضحة","test":"has:compare_block"},
    {"id":"A3","desc":"خلاصة تنفيذية ≤ 120 كلمة","test":"has:exec_summary"}
  ],
  "rubric":[{"kpi":"الملاءمة","weight":0.35},{"kpi":"الدقة","weight":0.35},{"kpi":"الوضوح البنيوي","weight":0.2},{"kpi":"الأسلوب","weight":0.1}],
  "llm_prompt_contract": {...}
}

11) هيكلية التطبيق (High-Level)

Core Services:

Ingestor: تنظيف/كشف اللغة/تطبيع.

Intentor: تصنيف المهمة/المجال.

Extractor: NER/متطلبات/قيود/مفردات أسلوب.

Synthesizer: افتراضات + مواصفات + Schema selection.

Assembler: بناء Prompt-Contract + EC-JSON.

Validator (Gate-0): فحوص rubric/قبول.

Executor (اختياري): تنفيذ الطلب على نموذج مختار.

Storage: وثائق EC-JSON موقّعة، سجلات جودة.

RAG (اختياري): مزود متبدّل، مع سياسات ثقة.

Model Router: اختيار النموذج الأنسب وفق نوع المهمة/اللغة/الطول.

12) فريق تحكيم مصغّر (اختياري، متوافق مع إطارك)

CE.Supervisor.Gate0: يتحقق من اكتمال EC-JSON ومطابقة Rubric.

CE.LatticeArchitect: يعيد تشكيل المواصفات لتكون قابلة للاختبار (قوالب/أوزان).

Arbiter/QA: يحسم التعارض بين القيود/الافتراضات ويضبط العتبات.

13) لوائح الجودة والخصوصية

عدم تمرير مواد حساسة للنموذج إن لم تكن لازمة.

توحيد اللغة الافتراضية إلى العربية ما لم يُطلب غير ذلك.

تسجيل الافتراضات دائمًا وإتاحة تتبع القرار (Traceability).

14) خطة تنفيذ MVP مختصرة

الأسبوع 1: Ingestor + Intentor + Extractor (قواعد + نموذج تصنيف خفيف).

الأسبوع 2: Synthesizer + مكتبة Defaults + Schema Contracts الأساسية (article/code/comparative_summary).

الأسبوع 3: Assembler + Validator (Structure/Length/Constraints) + API /engineer.

الأسبوع 4: Rubric scoring + Packs تخصصية أولية + توجيه نموذج اختياري /execute.

15) عقد قوالب قياسية (نماذج سريعة)

15.1 article.v1

{
  "title": "string",
  "abstract": "≤80 كلمة",
  "sections": [{"h2":"...", "paragraphs":["..."]}],
  "conclusion": "خلاصة عملية",
  "keywords": ["5–8 مفاتيح"]
}


15.2 code_snippet.v1

{
  "language": "ts|py|cpp|…",
  "files": [{"path":"...", "content":"..."}],
  "run_notes": "أوامر تشغيل/تجريب",
  "tests": [{"name":"smoke","cmd":"..."}]
}


15.3 comparative_summary.v1

{
  "intro": "تمهيد",
  "workA": {"summary":"...", "key_points":["..."]},
  "workB": {"summary":"...", "key_points":["..."]},
  "comparison": {"dimensions":["منهج","تطبيق","أثر"], "analysis":"..."},
  "exec_summary": "≤120 كلمة"
}
