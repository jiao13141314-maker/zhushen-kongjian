use super::*;
use maingodspace_core::schema::load_data_dir;

fn opening(seed:u64)->(EngineState,Lift,EventBuilder) {
    let dir=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data=load_data_dir(&dir).unwrap();
    let world=serde_json::from_str(include_str!("../../../../../data/season06/雾钟公馆.json")).unwrap();
    let mut s=EngineState::new(data.constants,data.rules,world,data.characters);
    s.seed=seed;
    let mut e=EventBuilder::default();
    for _ in 0..3 {
        advance(&mut s,&mut e,None).unwrap();
        s.round+=1;
    }
    let game=Lift::restore(&s).unwrap();
    (s,game,e)
}

#[test]
fn same_bell_different_badge_and_bent_pin_is_spent_once() {
    let (mut state,mut trade,mut e)=opening(11);
    let j=trade.public.pin.borrower.unwrap();
    let k=trade.public.pin.lender;
    let mut without=Lift::restore(&state).unwrap();
    without.public.seats[k].badge=k;
    without.public.seats[j].badge=j;
    without.public.pin.holder=Some(k);
    without.public.pin.borrower=None;
    let mut bell=|g:&mut Lift| {
        g.public.day+=1;
        g.jobs.fill(Some(Job::Lift));
        let mut live=Live{events:&mut e,round:state.round,save_seq:0,corr:"check".into()};
        g.dawn(&mut state,&mut live).unwrap();
        assert!(g.public.pin.bent);
        g.public.records.last().unwrap().called
    };
    assert_eq!(bell(&mut without),k);
    assert_eq!(bell(&mut trade),j);
    assert!(trade.public.seats[j].alive);
    assert_eq!(bell(&mut trade),j);
    assert!(!trade.public.seats[j].alive && trade.public.pin.holder.is_none());
    assert_eq!(trade.public.need(),6);
    assert_eq!(trade.public.records[0].badges[j],k);
}

#[test]
fn a_witness_cannot_learn_the_other_pockets_roles_or_a_sealed_choice() {
    let (mut s,mut g,mut e)=opening(9);
    let i=g.pockets.iter().position(|p|p.partner.is_none()).unwrap();
    let mut live=Live{events:&mut e,round:4,save_seq:0,corr:"test".into()};
    g.night(&mut s,&mut live,None);
    let capture=|g:&Lift|{
        let b=&g.public;
        let p=&g.pockets[i];
        let menu=p.job_menu(b,i);
        (b.visible(),p.perspective(b,i),menu.actions,menu.fallback)
    };
    let before=capture(&g);
    let x=g.pockets.iter().position(|p|p.partner.is_some()).unwrap();
    let y=g.pockets[x].partner.unwrap();
    let z=(0..g.pockets.len()).find(|&j|j!=i && j!=x && j!=y).unwrap();
    g.pockets[x].partner=None;
    g.pockets[y].partner=Some(z);
    g.pockets[z].partner=Some(y);
    g.pockets[z].notes.push((1,Job::Watch(x),Some(false)));
    g.pockets[x].nerve=1;
    g.jobs[x]=Some(Job::Lift);
    g.jobs[z]=Some(Job::Reverse);
    assert_eq!(capture(&g),before);
    assert!(!before.1.contains("同伙是"));
    assert!(!before.0.contains("你在第1班"));
}

#[test]
fn lever_and_reverse_leave_indistinguishable_oil_but_only_reverse_breaks_teeth() {
    let (mut state,mut game,mut e)=opening(2);
    let j=game.pockets.iter().position(|p|p.partner.is_some()).unwrap();
    let i=(j+1)%game.pockets.len();
    let mut compare=Lift::restore(&state).unwrap();
    let mut play=|g:&mut Lift,job:Job| {
        g.public.day=1;
        g.jobs.fill(Some(Job::Lift));
        g.jobs[j]=Some(job);
        g.jobs[i]=Some(Job::Watch(j));
        g.dawn(&mut state,&mut Live{events:&mut e,round:5,save_seq:0,corr:"oil".into()}).unwrap();
    };
    play(&mut game,Job::Reverse);
    play(&mut compare,Job::Lift);
    assert_eq!(game.pockets[i].notes,compare.pockets[i].notes);
    assert_eq!(game.pockets[i].notes[0].2,Some(true));
    assert_eq!((game.public.cracks,compare.public.cracks),(1,0));
    assert_eq!(game.public.notches+1,compare.public.notches);
    assert!(game.public.records[0].possible(j));
    let history=game.public.records[0].badges.clone();
    let other=(j+1)%history.len();
    game.public.seats[j].badge=history[other];
    game.public.seats[other].badge=history[j];
    assert!(game.public.records[0].possible(j));
}
