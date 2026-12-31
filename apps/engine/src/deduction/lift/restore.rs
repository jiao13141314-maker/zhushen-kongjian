use super::*;

impl Lift {
    pub(super) fn restore(state:&EngineState)->Result<Self,String> {
        let game: Self=serde_json::from_value(state.scenario_state.clone())
            .map_err(|_|"末班升笼记录无法读取，未重新发牌")?;
        if !game.valid(state) {return Err("升笼的工号、封条或发言记录损坏，未继续结算".into())}
        Ok(game)
    }

    fn valid(&self,s:&EngineState)->bool {
        let b=&self.public;
        let n=b.seats.len();
        let party=s.active_characters().count();
        let unique=|ids:&[usize]| ids.iter().all(|&i|i<n) && ids.iter().collect::<BTreeSet<_>>().len()==ids.len();
        let stage=self.next;
        if self.version!=2 || self.last_round==0 || !matches!((n,party),(7,3)|(8,4|5))
            || stage==Stage::Arrival || b.dial>=n || b.debt>=n || self.pockets.len()!=n
            || self.jobs.len()!=n || b.pin.lender!=party || b.pin.holder.is_some_and(|i|i>=n || !b.seats[i].alive)
            || b.pin.borrower.is_some_and(|i|i>=n || i==party) || b.pin.installed && b.pin.holder.is_some()
            || b.pin.repaid && (b.pin.borrower.is_none() || !b.pin.installed)
            || b.ticket.is_some_and(|i|i>=n || i<=party)
            || b.day>32 || b.cracks>3 || b.notches>256 || !unique(&b.order)
            || b.records.len()+usize::from(stage==Stage::Dawn)!=b.day as usize
            || b.seats.iter().enumerate().any(|(i,p)| {
                p.badge>=n || p.id.is_empty() || b.seats[..i].iter().any(|q|p.id==q.id || p.badge==q.badge)
                || p.trade!=i.checked_sub(party)
                || if i<party { !s.active_characters().any(|c| c.id==p.id) } else {s.character(&p.id).is_some()}
                || p.vote.is_some_and(|j|j>=n || i==j) || p.speech.is_some()!=b.order.contains(&i)
            })
        {return false}
        let valid_job=|i:Seat,job:Job|match job {
            Job::Call(j)|Job::Watch(j)=>j<n && i!=j,
            Job::Reverse=>self.pockets[i].partner.is_some(),
            _=>true,
        };
        if self.pockets.iter().filter(|p|p.partner.is_some()).count()!=2
            || self.pockets.iter().enumerate().any(|(i,p)| {
                p.partner.is_some_and(|j|j>=n || i==j || self.pockets[j].partner!=Some(i))
                    || p.notes.iter().any(|&(d,j,v)|d==0 || d>b.day || !valid_job(i,j) || v.is_some()!=matches!(j,Job::Watch(_)))
            })
            || self.jobs.iter().enumerate().any(|(i,o)| {
                o.is_some_and(|job| !valid_job(i,job) || match job {
                    Job::Watch(j)|Job::Call(j)=>self.jobs[j].is_none(),
                    _=>false,
                }) || (stage==Stage::Dawn && b.seats[i].alive!=o.is_some())
            })
            || (stage==Stage::Closed)!=b.winner.is_some() || self.result()!=b.winner
            || (stage==Stage::Verdict)!=b.nominee.is_some()
            || b.nominee.is_some_and(|j| j>=n || !b.seats[j].alive)
            || (stage==Stage::Return && (b.day==0 || b.pin.holder.is_none()))
            || (stage==Stage::Receipt && (b.day!=1 || b.ticket.is_none() || b.disclosed.is_some()
                || b.records.first().is_none_or(|r| r.slips.is_some())
                || !self.jobs.iter().any(|j| matches!(j, Some(Job::Call(_))))))
            || (matches!(stage,Stage::Bill|Stage::Deal) && b.day!=0)
            || (stage==Stage::Runoff && b.polls.last().is_none_or(|p|p.runoff || p.day!=b.day || p.leaders.len()<2))
            || b.polls.iter().any(|p|p.leaders.is_empty() || !unique(&p.leaders) || p.votes.len()!=n
                || p.votes.iter().enumerate().any(|(i,o)|o.is_some_and(|j|j==i || j>=n)))
        {return false}
        if b.records.iter().enumerate().any(|(k,r)| {
            r.day as usize!=k+1 || r.badges.len()!=n || !unique(&r.badges) || !unique(&r.present)
                || !r.present.contains(&r.called) || r.recovered.is_some_and(|i|i>=n)
                || r.slips.as_ref().is_some_and(|v|v.iter().any(|&(i,j)|i>=n || j>=n))
                || r.checks.iter().any(|&(i,_)|i>=n)
                || r.reports.iter().any(|&(i,st)|i>=n || match st {
                    Story::Caller(j)|Story::Saw(j,_)=>j>=n || j==i,_=>false
                })
        }) {return false}
        if b.trial.as_ref().is_some_and(|t| t.asker>=n || t.speaker>=n || t.target>=n
            || t.asker==t.speaker || t.counter.as_ref().is_some_and(|(i,_)| *i>=n || *i==t.speaker)) {
            return false;
        }
        if matches!(stage,Stage::Claims|Stage::Question|Stage::Answer|Stage::Rejoin|Stage::Ballot|Stage::Runoff|Stage::Verdict) {
            let Some(r)=b.records.last() else {return false};
            if b.living().any(|i| self.pockets[i].notes.last().is_none_or(|x| x.0!=b.day)
                || self.jobs[i].is_none() || stage!=Stage::Claims && !r.reports.iter().any(|&(j,_)|i==j)) {
                return false;
            }
            if stage==Stage::Runoff && b.polls.last().unwrap().leaders.iter().any(|&i|!b.seats[i].alive) {return false}
            if matches!(stage,Stage::Answer|Stage::Rejoin) {
                let Some(t)=&b.trial else {return false};
                if !b.seats[t.speaker].alive || !b.seats[t.asker].alive || !b.seats[t.target].alive
                    || stage==Stage::Rejoin && t.counter.as_ref().is_none_or(|(i,_)|!b.seats[*i].alive) {return false}
            }
        }
        true
    }
}
