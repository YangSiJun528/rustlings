// 축구 경기 점수 목록이 한 줄에 하나씩 주어집니다. 각 줄의 형식은
// "<team_1_name>,<team_2_name>,<team_1_goals>,<team_2_goals>"입니다.
// 예: "England,France,4,2"(잉글랜드가 4골, 프랑스가 2골을 넣었습니다.)
//
// 팀 이름, 해당 팀이 넣은 총 득점, 해당 팀이 허용한 총 실점을 담은
// 점수표를 만들어야 합니다.

use std::collections::HashMap;

// 팀의 득실점 상세 정보를 저장하는 구조체입니다.
#[derive(Default)]
struct TeamScores {
    goals_scored: u8,
    goals_conceded: u8,
}

fn build_scores_table(results: &str) -> HashMap<&str, TeamScores> {
    // 팀 이름이 키이고 연결된 구조체가 값입니다.
    let mut scores = HashMap::<&str, TeamScores>::new();

    for line in results.lines() {
        let mut split_iterator = line.split(',');
        // 참고: 아직 에러 처리를 배우지 않았으므로 `unwrap`을 사용합니다.
        let team_1_name = split_iterator.next().unwrap();
        let team_2_name = split_iterator.next().unwrap();
        let team_1_score: u8 = split_iterator.next().unwrap().parse().unwrap();
        let team_2_score: u8 = split_iterator.next().unwrap().parse().unwrap();

        // TODO: 추출한 상세 정보로 점수표를 채우세요.
        // 1번 팀의 득점은 2번 팀의 실점이고, 마찬가지로 2번 팀의 득점은
        // 1번 팀의 실점이라는 점에 유의하세요.
    }

    scores
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESULTS: &str = "England,France,4,2
France,Italy,3,1
Poland,Spain,2,0
Germany,England,2,1
England,Spain,1,0";

    #[test]
    fn build_scores() {
        let scores = build_scores_table(RESULTS);

        assert!(["England", "France", "Germany", "Italy", "Poland", "Spain"]
            .into_iter()
            .all(|team_name| scores.contains_key(team_name)));
    }

    #[test]
    fn validate_team_score_1() {
        let scores = build_scores_table(RESULTS);
        let team = scores.get("England").unwrap();
        assert_eq!(team.goals_scored, 6);
        assert_eq!(team.goals_conceded, 4);
    }

    #[test]
    fn validate_team_score_2() {
        let scores = build_scores_table(RESULTS);
        let team = scores.get("Spain").unwrap();
        assert_eq!(team.goals_scored, 0);
        assert_eq!(team.goals_conceded, 3);
    }
}
