use super::*;

// 保留真实关系，即使某个人抽到代班鬼，他所顶替的工作、欠款和对外称呼仍然成立。
pub(super) const STAFF: [(&str,&str,u8,u8);4]=[
    ("任红缨","绞车钳工。你认出井下弟弟的敲门声。宁可挨骂也要抢修，最不愿别人扣住销子。",72,92),
    ("罗知行","账房。你替矿主漏记了十二个人，想收回饭票，怕活人追问。要是工号条晒出来，你愿先承认自己写过。",21,36),
    ("高秉顺","送饭师傅。闺女明早出嫁，十二份饭钱还没结。你宁可信来讨饭的人，不肯轻信空白账簿。",58,74),
    ("蒲巧珍","洗衣房的寡妇。你为去年的欠薪找过账房三次，宁可把监工引向别人，也要把票根带出去。",81,45),
];

pub(super) fn oil(yes:bool) -> &'static str {if yes {"有蓝油"} else {"干干净净"}}

pub(super) fn short(b:&Board,st:Story) -> String {
    match st {
        Story::Lever=>"扶过正闸".into(),
        Story::Caller(j)=>format!("写了{}的号",b.name(j)),
        Story::Saw(j,yes)=>format!("看到{}袖口{}",b.name(j),oil(yes)),
        Story::Salvage=>"去栅门那边拿销子".into(),
        Story::Clean=>"没碰闸".into(),
    }
}

pub(super) fn testimony(b:&Board,i:Seat,story:Story) -> String {
    let actor=b.seats[i].trade;
    let voice=(i+b.day as usize)%5;
    let repeated=b.records.iter().rev().nth(1).is_some_and(|r|r.reports.contains(&(i,story)));
    match story {
        Story::Lever if repeated && actor.is_some()=>match actor {
            Some(0)=>"我还守着正闸。听见井下那一长一短了吧？我弟还在等。".into(),
            Some(1)=>"我这班又替你们扳了一回正闸。账簿摊在那儿，谁爱看谁看。".into(),
            Some(2)=>"我又搭了一把。你们扳的时候喊个数，别把我的肩挤断了。".into(),
            _=>"又去扶了一回正闸。这件衣服我算是洗不出来了。".into(),
        },
        Story::Lever=>match actor {
            Some(0)=>"正闸有一段涩得很。我拿胳膊压的，油一直蹭到肘弯。".into(),
            Some(1)=>"我也帮着扳了。真不该穿这件白的，洗都洗不掉。".into(),
            Some(2)=>"挑饭练出来的肩膀，扳一下正闸还成。这半边衣服算赔进去了。".into(),
            Some(3)=>"我帮着扶了正闸。这种油得用碱搓，清水涮不掉。".into(),
            _=>[
                "我扶的正闸。袖子是脏的，你们尽管验。",
                "我在绞车边上出力，油肯定有。要说我拉倒车，凭什么？",
                "我往上扳了一下，蹭了油。这一下得算到正闸上。",
                "起笼那边缺人，我就搭了把手。白纸给我留一角。",
                "我碰过闸，摁的是往上走的那头。油还没干。",
            ][voice].into(),
        },
        Story::Caller(j)=>{
            let who=b.name(j);
            let num=b.num(j);
            if b.pin.borrower==Some(j) && b.pin.holder==Some(j) && b.day>1 {
                return format!("我填了{who}的{num}号。说好数完票就还的销子，到现在还没装上。");
            }
            if b.polls.last().is_some_and(|p|p.votes[j]==Some(i)) {
                return format!("这回轮我写{who}的号了。{num}号。上一班那一票，我记着呢。");
            }
            match actor {
                Some(0)=>format!("{num}号是我填的，挂在{who}身上。我得留在这儿修车。你们谁会校那根销子？"),
                Some(1)=>format!("我写了{num}号，{who}。拿账上的字一对就知道，我赖不掉。"),
                Some(2)=>format!("条子是我塞的，填了{who}的{num}号。我闺女明早出门，总得有人送她。"),
                Some(3)=>format!("我把{who}的号递进去了，{num}号。我得活着出去，家里还等我讨那笔抚恤钱。"),
                _=>[
                    format!("我写的是{num}号。那块牌挂在{who}身上，我看清了才下的笔。"),
                    format!("那张写着{num}号的条子是我的。我怕监工来抓我，就填了{who}的号。"),
                    format!("我填了{who}，{num}号。你们要查字迹，我把名字也签上。"),
                    format!("别猜谁去过点工夹了。我去的。写了{who}的{num}号。"),
                    format!("我没去扶闸。我把{num}号塞进了夹子，指的就是{who}。"),
                ][voice].clone(),
            }
        }
        Story::Saw(j,dirty)=>{
            let who=b.name(j);
            match (dirty,voice) {
                (true,0)=>format!("{who}，别往里卷了。我看见你袖子上那道蓝的了。"),
                (true,1)=>format!("我从侧窗看见{who}的袖子沾了油。拉哪边，窗框挡住了。"),
                (true,2)=>format!("我盯的是{who}。胳膊一抬，袖口底下蓝了一块。"),
                (true,3)=>format!("别人我说不准，{who}挨过闸柄，袖子上有油。"),
                (true,_)=>format!("{who}从我眼前过去，袖边湿亮，沾的是蓝油。"),
                (false,0)=>format!("我看过{who}两只袖子，连个油点都没有。"),
                (false,1)=>format!("我正对着侧窗。{who}两只胳膊都露着，袖口是干净的。"),
                (false,2)=>format!("{who}，我替你说一句。刚才你袖口没沾蓝油。"),
                (false,3)=>format!("我专门盯了{who}。袖子没脏。点工条写没写，我可没看见。"),
                (false,_)=>format!("那会儿{who}离我近，两只袖子都是干的。"),
            }
        }
        Story::Salvage=>"我去栅门底下掏销子，满胳膊锈，没碰蓝油。".into(),
        Story::Clean if actor.is_some()=>match actor {
            Some(0)=>"修车是我的活，可这一班我根本没摸闸。袖子随你们验。".into(),
            Some(1)=>"账上的事等会儿再问。先看我这件白衬衫，哪儿有蓝油？".into(),
            Some(2)=>"我就这一件干净衣裳，明早还要穿。你们看，没油。".into(),
            _=>"我天天替人洗衣服，油沾上是什么样我知道。看，两边都没沾。".into(),
        },
        Story::Clean=>[
            "我没摸闸。我站在哪儿，等验完再说。",
            "不管谁写了条，先把车修好。我的袖子没沾油。",
            "我的袖子是干净的。我也想知道谁去了倒车那边。",
            "没油。至于我那会儿在看谁，先容我留一句。",
            "扳闸的活我没做，你们可以验我的衣服。",
        ][voice].into(),
    }
}

pub(super) fn question(b:&Board,asker:Seat,subject:Seat,story:Story) -> String {
    let who=b.name(subject);
    match story {
        Story::Saw(j,yes) if j==asker=>format!("{who}，你说我袖口{}，敢不敢当着大家再看一眼？",oil(yes)),
        Story::Saw(j,yes)=>format!("{who}，你说{}袖口{}。隔着侧窗看得那么准？把白纸铺开，咱们验。",b.name(j),oil(yes)),
        Story::Caller(j)=>format!("{who}，你认了{}号那张条。一个人一班只够跑一处，你袖子上就不该有油，对吧？",b.num(j)),
        Story::Salvage=>format!("{who}，你说去掏销子。门上只有锈，你敢把两只袖口都印下来吗？"),
        Story::Lever if b.records.last().is_some_and(|r|r.possible(subject))=>
            format!("{who}，倒车印跟你这块牌合得上。你说你扶的正闸，先把袖子摁下去，拿什么证明你往上扳？"),
        Story::Lever=>format!("{who}，你说帮忙扶过正闸，蓝油总该有一点吧？把袖子摁下去。"),
        Story::Clean=>format!("{who}，你说你没摸过闸。这张纸还是白的，敢压一下吗？"),
    }
}

#[derive(Clone,Copy)]
pub(super) enum Defense { Explain, Show, Counter(Seat) }

pub(super) fn answer(b:&Board,t:&Trial,story:Story,defense:Defense) -> String {
    let who=b.name(t.asker);
    let reply=match (story,t.actual==t.claim) {
        (Story::Saw(_,true),false)=>"纸上没印子。那一块蓝的我认错了，这句我收回。",
        (Story::Saw(_,false),false)=>"油都透到纸背了。刚才我替人担保，这会儿我撤回。",
        (Story::Saw(_,true),true)=>"蓝印就在这儿。我能证明袖子脏，没说看见谁把车倒下去。",
        (Story::Saw(_,false),true)=>"你也看见了，纸是白的。至少这班，这双手没拉过闸。",
        (Story::Lever,true)=>"有油我认。两边的闸用同一把油刷，单靠这个我证明不了方向。去对齿印。",
        (Story::Lever,false)=>"纸是白的。我没搭上手，怕你们问我干什么去了，刚才撒了谎。",
        (Story::Caller(_),true)=>"对，袖口没油。我写了那张条。恨我也别把倒车算我头上。",
        (Story::Salvage,true)=>"敢。锈是红的，倒车闸那边才会蹭上蓝油。",
        (Story::Clean,true)=>"两只都印过了吧？干干净净。我没动过车。",
        _=>"是有油。刚才我没说实话，怕你们先把我送到铁栅外。",
    };
    let extra=match defense {
        Defense::Explain=>String::new(),
        Defense::Show=>"我自己的两只袖子也给你，压在旁边比。".into(),
        Defense::Counter(j) if j==t.asker=>"你倒说说，你自己那会儿在忙什么？".into(),
        Defense::Counter(j)=>format!("我倒想听{}把刚才的话再讲一遍。",b.name(j)),
    };
    format!("{who}，{reply}{extra}")
}
