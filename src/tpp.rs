use crate::types::{
    faction_profile, AiPersonality, BuildingKind, FactionProfile, UnitKind, DOOR_COST, HOUSE_COST,
    PLANE_COST, REACTOR_COST, SOLDIER_COST, TURRET_COST, WALL_COST, WORKER_COST,
};
use macroquad::prelude::Color;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TppAirMode {
    Auto,
    Assault,
    Mining,
}

#[derive(Clone, Debug)]
pub struct TppScript {
    pub name: String,
    pub profile: FactionProfile,
    pub color: Color,
    pub archetype: String,
    pub rules: Vec<TppRule>,
    pub source: String,
}

#[derive(Clone, Debug)]
pub struct TppRule {
    pub condition: TppExpr,
    pub actions: Vec<TppAction>,
}

#[derive(Clone, Debug)]
pub enum TppAction {
    BuildUnit(UnitKind),
    BuildStructure(BuildingKind),
    SetReserve(TppExpr),
    SetBonusExtra(TppExpr),
    SetAirMode(TppAirMode),
    Stop,
}

#[derive(Clone, Debug)]
pub enum TppExpr {
    Num(f32),
    Bool(bool),
    Var(String),
    UnaryNeg(Box<TppExpr>),
    Not(Box<TppExpr>),
    BinOp {
        op: BinOp,
        left: Box<TppExpr>,
        right: Box<TppExpr>,
    },
    Call {
        name: String,
        args: Vec<TppExpr>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Clone, Copy, Debug)]
pub struct TppContext {
    pub cycle: f32,
    pub timer: f32,
    pub quota: f32,
    pub res: f32,
    pub spendable: f32,
    pub reserve: f32,
    pub workers: f32,
    pub soldiers: f32,
    pub planes: f32,
    pub turrets: f32,
    pub reactors: f32,
    pub walls: f32,
    pub doors: f32,
    pub houses: f32,
    pub enemies: f32,
    pub defenders: f32,
    pub enemy_near: bool,
    pub base_hp: f32,
    pub base_max_hp: f32,
    pub base_under_attack: bool,
    pub rewards: f32,
    pub quiet: bool,
    pub power_used: f32,
    pub power_cap: f32,
    pub alive_factions: f32,
    pub win_mode: bool,
    pub house_income: f32,
    pub total_mined: f32,
}

#[derive(Clone, Debug, Default)]
pub struct TppDecision {
    pub unit_build: Option<UnitKind>,
    pub building_build: Option<BuildingKind>,
    pub reserve_override: Option<f32>,
    pub bonus_override: Option<f32>,
    pub air_mode: Option<TppAirMode>,
}

impl TppContext {
    pub fn get_var(&self, name: &str) -> f32 {
        match name {
            "cycle" => self.cycle,
            "timer" => self.timer,
            "quota" => self.quota,
            "res" | "resources" => self.res,
            "spendable" => self.spendable,
            "reserve" => self.reserve,
            "workers" => self.workers,
            "soldiers" => self.soldiers,
            "planes" => self.planes,
            "turrets" => self.turrets,
            "reactors" => self.reactors,
            "walls" => self.walls,
            "doors" => self.doors,
            "houses" => self.houses,
            "enemies" => self.enemies,
            "defenders" => self.defenders,
            "enemy_near" => if self.enemy_near { 1.0 } else { 0.0 },
            "base_hp" => self.base_hp,
            "base_max_hp" => self.base_max_hp,
            "base_under_attack" => if self.base_under_attack { 1.0 } else { 0.0 },
            "rewards" => self.rewards,
            "quiet" => if self.quiet { 1.0 } else { 0.0 },
            "power_used" => self.power_used,
            "power_cap" => self.power_cap,
            "alive_factions" => self.alive_factions,
            "win_mode" => if self.win_mode { 1.0 } else { 0.0 },
            "house_income" => self.house_income,
            "total_mined" => self.total_mined,
            "worker_cost" => WORKER_COST,
            "soldier_cost" => SOLDIER_COST,
            "plane_cost" => PLANE_COST,
            "wall_cost" => WALL_COST,
            "door_cost" => DOOR_COST,
            "turret_cost" => TURRET_COST,
            "reactor_cost" => REACTOR_COST,
            "house_cost" => HOUSE_COST,
            _ => 0.0,
        }
    }
}

impl TppExpr {
    pub fn eval(&self, ctx: &TppContext) -> f32 {
        match self {
            TppExpr::Num(n) => *n,
            TppExpr::Bool(b) => if *b { 1.0 } else { 0.0 },
            TppExpr::Var(name) => ctx.get_var(name),
            TppExpr::UnaryNeg(inner) => -inner.eval(ctx),
            TppExpr::Not(inner) => if inner.eval(ctx) == 0.0 { 1.0 } else { 0.0 },
            TppExpr::BinOp { op, left, right } => {
                match op {
                    BinOp::And => {
                        if left.eval(ctx) != 0.0 && right.eval(ctx) != 0.0 { 1.0 } else { 0.0 }
                    }
                    BinOp::Or => {
                        if left.eval(ctx) != 0.0 || right.eval(ctx) != 0.0 { 1.0 } else { 0.0 }
                    }
                    _ => {
                        let a = left.eval(ctx);
                        let b = right.eval(ctx);
                        match op {
                            BinOp::Add => a + b,
                            BinOp::Sub => a - b,
                            BinOp::Mul => a * b,
                            BinOp::Div => if b.abs() < 1e-6 { 0.0 } else { a / b },
                            BinOp::Eq => if (a - b).abs() < 1e-4 { 1.0 } else { 0.0 },
                            BinOp::Ne => if (a - b).abs() >= 1e-4 { 1.0 } else { 0.0 },
                            BinOp::Lt => if a < b { 1.0 } else { 0.0 },
                            BinOp::Le => if a <= b { 1.0 } else { 0.0 },
                            BinOp::Gt => if a > b { 1.0 } else { 0.0 },
                            BinOp::Ge => if a >= b { 1.0 } else { 0.0 },
                            BinOp::And | BinOp::Or => unreachable!(),
                        }
                    }
                }
            }
            TppExpr::Call { name, args } => match name.as_str() {
                "min" if args.len() == 2 => args[0].eval(ctx).min(args[1].eval(ctx)),
                "max" if args.len() == 2 => args[0].eval(ctx).max(args[1].eval(ctx)),
                "clamp" if args.len() == 3 => {
                    let lo = args[1].eval(ctx);
                    let hi = args[2].eval(ctx).max(lo);
                    args[0].eval(ctx).clamp(lo, hi)
                }
                "abs" if args.len() == 1 => args[0].eval(ctx).abs(),
                _ => 0.0,
            },
        }
    }
}

impl TppScript {
    pub fn eval(&self, ctx: &mut TppContext) -> TppDecision {
        let mut decision = TppDecision::default();
        for rule in &self.rules {
            if rule.condition.eval(ctx) == 0.0 {
                continue;
            }
            let mut should_stop = false;
            for act in &rule.actions {
                match act {
                    TppAction::SetReserve(expr) => {
                        let r = expr.eval(ctx).max(0.0);
                        decision.reserve_override = Some(r);
                        ctx.reserve = r;
                        ctx.spendable = ctx.res - r;
                    }
                    TppAction::SetBonusExtra(expr) => {
                        decision.bonus_override = Some(expr.eval(ctx).max(0.0));
                    }
                    TppAction::SetAirMode(mode) => {
                        decision.air_mode = Some(*mode);
                    }
                    TppAction::BuildUnit(kind) => {
                        if decision.unit_build.is_none() {
                            decision.unit_build = Some(*kind);
                        }
                    }
                    TppAction::BuildStructure(kind) => {
                        if decision.building_build.is_none() {
                            decision.building_build = Some(*kind);
                        }
                    }
                    TppAction::Stop => {
                        should_stop = true;
                        break;
                    }
                }
            }
            if should_stop {
                break;
            }
        }
        decision
    }
}

#[derive(Clone, Debug, PartialEq)]
enum TokenKind {
    Ident(String),
    Str(String),
    Num(f32),
    ColorHex(Color),
    LBrace,
    RBrace,
    LParen,
    RParen,
    Comma,
    Eq,
    EqEq,
    BangEq,
    Lt,
    Le,
    Gt,
    Ge,
    Plus,
    Minus,
    Star,
    Slash,
    AndAnd,
    OrOr,
    Bang,
    Eof,
}

#[derive(Clone, Debug)]
struct Token {
    kind: TokenKind,
    line: usize,
}

fn parse_hex_color(hex: &str, line: usize) -> Result<Color, String> {
    let digits = hex.trim_start_matches('#');
    if digits.len() != 6 {
        return Err(format!("Line {}: invalid hex color '{}', expected #RRGGBB", line, hex));
    }
    let r = u8::from_str_radix(&digits[0..2], 16)
        .map_err(|_| format!("Line {}: invalid hex color '{}'", line, hex))?;
    let g = u8::from_str_radix(&digits[2..4], 16)
        .map_err(|_| format!("Line {}: invalid hex color '{}'", line, hex))?;
    let b = u8::from_str_radix(&digits[4..6], 16)
        .map_err(|_| format!("Line {}: invalid hex color '{}'", line, hex))?;
    Ok(Color::from_rgba(r, g, b, 255))
}

fn tokenize(src: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;

    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() || c == ';' {
            i += 1;
            continue;
        }
        // Comments: // ...
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        // Hex color #RRGGBB or # comment
        if c == '#' {
            let mut j = i + 1;
            let mut hex = String::new();
            while j < chars.len() && chars[j].is_ascii_hexdigit() && hex.len() < 7 {
                hex.push(chars[j]);
                j += 1;
            }
            let next_delim = j >= chars.len() || !chars[j].is_ascii_alphanumeric();
            if hex.len() == 6 && next_delim {
                let col = parse_hex_color(&hex, line)?;
                tokens.push(Token {
                    kind: TokenKind::ColorHex(col),
                    line,
                });
                i = j;
                continue;
            }
            // Otherwise treat '#' as a line comment
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        // String literal
        if c == '"' {
            i += 1;
            let start_line = line;
            let mut s = String::new();
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\n' {
                    line += 1;
                }
                s.push(chars[i]);
                i += 1;
            }
            if i >= chars.len() {
                return Err(format!("Line {}: unterminated string literal", start_line));
            }
            i += 1;
            tokens.push(Token {
                kind: TokenKind::Str(s),
                line: start_line,
            });
            continue;
        }
        // Number literal
        if c.is_ascii_digit() {
            let mut s = String::new();
            let mut has_dot = false;
            while i < chars.len() && (chars[i].is_ascii_digit() || (chars[i] == '.' && !has_dot)) {
                if chars[i] == '.' {
                    has_dot = true;
                }
                s.push(chars[i]);
                i += 1;
            }
            let n = s
                .parse::<f32>()
                .map_err(|_| format!("Line {}: invalid number '{}'", line, s))?;
            tokens.push(Token {
                kind: TokenKind::Num(n),
                line,
            });
            continue;
        }
        // Identifier / keyword
        if c.is_ascii_alphabetic() || c == '_' {
            let mut s = String::new();
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                s.push(chars[i]);
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Ident(s.to_ascii_lowercase()),
                line,
            });
            continue;
        }
        // Two-char operators
        let next = chars.get(i + 1).copied();
        match (c, next) {
            ('=', Some('=')) => {
                tokens.push(Token { kind: TokenKind::EqEq, line });
                i += 2;
                continue;
            }
            ('!', Some('=')) => {
                tokens.push(Token { kind: TokenKind::BangEq, line });
                i += 2;
                continue;
            }
            ('<', Some('=')) => {
                tokens.push(Token { kind: TokenKind::Le, line });
                i += 2;
                continue;
            }
            ('>', Some('=')) => {
                tokens.push(Token { kind: TokenKind::Ge, line });
                i += 2;
                continue;
            }
            ('&', Some('&')) => {
                tokens.push(Token { kind: TokenKind::AndAnd, line });
                i += 2;
                continue;
            }
            ('|', Some('|')) => {
                tokens.push(Token { kind: TokenKind::OrOr, line });
                i += 2;
                continue;
            }
            _ => {}
        }
        // Single-char punctuation/operators
        let kind = match c {
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            ',' => TokenKind::Comma,
            '=' => TokenKind::Eq,
            '<' => TokenKind::Lt,
            '>' => TokenKind::Gt,
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '!' => TokenKind::Bang,
            _ => return Err(format!("Line {}: unexpected character '{}'", line, c)),
        };
        tokens.push(Token { kind, line });
        i += 1;
    }

    tokens.push(Token { kind: TokenKind::Eof, line });
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        tok
    }

    fn expect_ident(&mut self, expected: &str) -> Result<(), String> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Ident(ref s) if s == expected => Ok(()),
            _ => Err(format!("Line {}: expected '{}', got {:?}", tok.line, expected, tok.kind)),
        }
    }

    fn expect(&mut self, expected: &TokenKind) -> Result<(), String> {
        let tok = self.advance();
        if &tok.kind == expected {
            Ok(())
        } else {
            Err(format!("Line {}: expected {:?}, got {:?}", tok.line, expected, tok.kind))
        }
    }

    fn parse_script(&mut self, source: &str, default_color_idx: usize) -> Result<TppScript, String> {
        self.expect_ident("ai")?;
        let name_tok = self.advance();
        let name = match name_tok.kind {
            TokenKind::Str(s) if !s.trim().is_empty() => s.trim().to_string(),
            _ => return Err(format!("Line {}: expected non-empty AI name string after 'ai'", name_tok.line)),
        };
        self.expect(&TokenKind::LBrace)?;

        let mut profile = faction_profile(default_color_idx);
        let mut color = profile.color;
        let mut archetype = "T++ Script".to_string();
        let mut rules = Vec::new();

        while self.peek().kind != TokenKind::RBrace && self.peek().kind != TokenKind::Eof {
            let tok = self.advance();
            match tok.kind {
                TokenKind::Ident(key) if key == "when" || key == "if" => {
                    let cond = self.parse_or()?;
                    self.expect(&TokenKind::LBrace)?;
                    let mut actions = Vec::new();
                    while self.peek().kind != TokenKind::RBrace && self.peek().kind != TokenKind::Eof {
                        actions.push(self.parse_action()?);
                    }
                    self.expect(&TokenKind::RBrace)?;
                    rules.push(TppRule { condition: cond, actions });
                }
                TokenKind::Ident(key) => {
                    self.expect(&TokenKind::Eq)?;
                    self.parse_property(&key, tok.line, &mut profile, &mut color, &mut archetype)?;
                }
                _ => {
                    return Err(format!(
                        "Line {}: expected property assignment or 'when' rule, got {:?}",
                        tok.line, tok.kind
                    ));
                }
            }
        }

        self.expect(&TokenKind::RBrace)?;

        profile.name = "Custom T++";
        profile.short_name = "Custom";
        profile.archetype = "T++ Script";
        profile.color = color;

        Ok(TppScript {
            name,
            profile,
            color,
            archetype,
            rules,
            source: source.to_string(),
        })
    }

    fn parse_property(
        &mut self,
        key: &str,
        line: usize,
        profile: &mut FactionProfile,
        color: &mut Color,
        archetype: &mut String,
    ) -> Result<(), String> {
        let tok = self.advance();
        match key {
            "color" => match tok.kind {
                TokenKind::ColorHex(c) => *color = c,
                _ => return Err(format!("Line {}: 'color' expects #RRGGBB hex value", line)),
            },
            "archetype" => match tok.kind {
                TokenKind::Str(s) => *archetype = s,
                _ => return Err(format!("Line {}: 'archetype' expects a quoted string", line)),
            },
            "personality" => match tok.kind {
                TokenKind::Ident(ref s) | TokenKind::Str(ref s) => {
                    let lower = s.to_ascii_lowercase();
                    profile.personality = match lower.as_str() {
                        "balanced" => AiPersonality::Balanced,
                        "aggressive" => AiPersonality::Aggressive,
                        "economic" => AiPersonality::Economic,
                        "tribute_hunter" | "tributehunter" => AiPersonality::TributeHunter,
                        _ => return Err(format!("Line {}: unknown personality '{}'", line, s)),
                    };
                }
                _ => return Err(format!("Line {}: 'personality' expects balanced|aggressive|economic|tribute_hunter", line)),
            },
            "workers" => profile.target_workers = self.as_usize(&tok, line)?.clamp(1, 20),
            "planes" => profile.target_planes = self.as_usize(&tok, line)?.clamp(0, 8),
            "turrets" => profile.target_turrets = self.as_usize(&tok, line)?.clamp(0, 8),
            "walls" => profile.max_walls = self.as_usize(&tok, line)?.clamp(0, 40),
            "doors_ratio" => profile.door_wall_ratio = self.as_usize(&tok, line)?.clamp(1, 12),
            "bonus_extra" => profile.bonus_threshold_extra = self.as_f32(&tok, line)?.max(0.0),
            "reserve_early" => profile.reserve_early_factor = self.as_f32(&tok, line)?.clamp(0.0, 2.0),
            "reserve_urgent" => profile.reserve_urgent_factor = self.as_f32(&tok, line)?.clamp(0.0, 2.5),
            "fort_soldiers" => profile.fort_early_soldiers = self.as_usize(&tok, line)?.clamp(0, 18),
            "assault_soldiers" => profile.assault_min_soldiers = self.as_usize(&tok, line)?.clamp(2, 18),
            "early_soldiers" => profile.max_soldiers_early = self.as_usize(&tok, line)?.clamp(0, 18),
            "wall_bias" => profile.wall_enemy_bias = self.as_f32(&tok, line)?.clamp(-4.0, 6.0),
            "turret_dist" => profile.turret_dist_target = self.as_f32(&tok, line)?.clamp(2.0, 5.5),
            "wave" => profile.wave_freq = self.as_f32(&tok, line)?.clamp(0.0, 8.0),
            _ => return Err(format!("Line {}: unknown property '{}'", line, key)),
        }
        Ok(())
    }

    fn as_f32(&self, tok: &Token, line: usize) -> Result<f32, String> {
        match tok.kind {
            TokenKind::Num(n) => Ok(n),
            _ => Err(format!("Line {}: expected number, got {:?}", line, tok.kind)),
        }
    }

    fn as_usize(&self, tok: &Token, line: usize) -> Result<usize, String> {
        Ok(self.as_f32(tok, line)?.max(0.0).round() as usize)
    }

    fn parse_action(&mut self) -> Result<TppAction, String> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Ident(ref kw) if kw == "build" => {
                let target = self.advance();
                match target.kind {
                    TokenKind::Ident(ref t) => match t.as_str() {
                        "worker" => Ok(TppAction::BuildUnit(UnitKind::Worker)),
                        "soldier" => Ok(TppAction::BuildUnit(UnitKind::Soldier)),
                        "plane" => Ok(TppAction::BuildUnit(UnitKind::Plane)),
                        "wall" => Ok(TppAction::BuildStructure(BuildingKind::Wall)),
                        "door" => Ok(TppAction::BuildStructure(BuildingKind::Door)),
                        "turret" => Ok(TppAction::BuildStructure(BuildingKind::Turret)),
                        "reactor" => Ok(TppAction::BuildStructure(BuildingKind::Reactor)),
                        "house" => Ok(TppAction::BuildStructure(BuildingKind::House)),
                        _ => Err(format!("Line {}: unknown build target '{}'", target.line, t)),
                    },
                    _ => Err(format!("Line {}: expected unit/building name after 'build'", target.line)),
                }
            }
            TokenKind::Ident(ref kw) if kw == "reserve" => {
                let expr = self.parse_or()?;
                Ok(TppAction::SetReserve(expr))
            }
            TokenKind::Ident(ref kw) if kw == "bonus" => {
                let expr = self.parse_or()?;
                Ok(TppAction::SetBonusExtra(expr))
            }
            TokenKind::Ident(ref kw) if kw == "air" => {
                let mode_tok = self.advance();
                match mode_tok.kind {
                    TokenKind::Ident(ref m) => match m.as_str() {
                        "auto" => Ok(TppAction::SetAirMode(TppAirMode::Auto)),
                        "assault" => Ok(TppAction::SetAirMode(TppAirMode::Assault)),
                        "mining" => Ok(TppAction::SetAirMode(TppAirMode::Mining)),
                        _ => Err(format!("Line {}: expected auto|assault|mining after 'air'", mode_tok.line)),
                    },
                    _ => Err(format!("Line {}: expected air mode after 'air'", mode_tok.line)),
                }
            }
            TokenKind::Ident(ref kw) if kw == "stop" => Ok(TppAction::Stop),
            _ => Err(format!("Line {}: unknown action {:?}", tok.line, tok.kind)),
        }
    }

    fn parse_or(&mut self) -> Result<TppExpr, String> {
        let mut left = self.parse_and()?;
        while matches!(self.peek().kind, TokenKind::OrOr)
            || matches!(&self.peek().kind, TokenKind::Ident(s) if s == "or")
        {
            self.advance();
            let right = self.parse_and()?;
            left = TppExpr::BinOp {
                op: BinOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<TppExpr, String> {
        let mut left = self.parse_equality()?;
        while matches!(self.peek().kind, TokenKind::AndAnd)
            || matches!(&self.peek().kind, TokenKind::Ident(s) if s == "and")
        {
            self.advance();
            let right = self.parse_equality()?;
            left = TppExpr::BinOp {
                op: BinOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<TppExpr, String> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::EqEq => BinOp::Eq,
                TokenKind::BangEq => BinOp::Ne,
                _ => break,
            };
            self.advance();
            let right = self.parse_comparison()?;
            left = TppExpr::BinOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<TppExpr, String> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Lt => BinOp::Lt,
                TokenKind::Le => BinOp::Le,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::Ge => BinOp::Ge,
                _ => break,
            };
            self.advance();
            let right = self.parse_term()?;
            left = TppExpr::BinOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<TppExpr, String> {
        let mut left = self.parse_factor()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_factor()?;
            left = TppExpr::BinOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<TppExpr, String> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = TppExpr::BinOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<TppExpr, String> {
        match self.peek().kind.clone() {
            TokenKind::Minus => {
                self.advance();
                Ok(TppExpr::UnaryNeg(Box::new(self.parse_unary()?)))
            }
            TokenKind::Bang => {
                self.advance();
                Ok(TppExpr::Not(Box::new(self.parse_unary()?)))
            }
            TokenKind::Ident(ref s) if s == "not" => {
                self.advance();
                Ok(TppExpr::Not(Box::new(self.parse_unary()?)))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<TppExpr, String> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Num(n) => Ok(TppExpr::Num(n)),
            TokenKind::Ident(ref s) if s == "true" => Ok(TppExpr::Bool(true)),
            TokenKind::Ident(ref s) if s == "false" => Ok(TppExpr::Bool(false)),
            TokenKind::Ident(name) => {
                if self.peek().kind == TokenKind::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    if self.peek().kind != TokenKind::RParen {
                        loop {
                            args.push(self.parse_or()?);
                            if self.peek().kind == TokenKind::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(&TokenKind::RParen)?;
                    Ok(TppExpr::Call { name, args })
                } else {
                    Ok(TppExpr::Var(name))
                }
            }
            TokenKind::LParen => {
                let expr = self.parse_or()?;
                self.expect(&TokenKind::RParen)?;
                Ok(expr)
            }
            _ => Err(format!("Line {}: unexpected token {:?} in expression", tok.line, tok.kind)),
        }
    }
}

pub fn parse_tpp(source: &str, default_color_idx: usize) -> Result<TppScript, String> {
    let tokens = tokenize(source)?;
    let mut parser = Parser { tokens, pos: 0 };
    parser.parse_script(source, default_color_idx)
}

pub fn load_scripts_from_dir() -> (Vec<std::sync::Arc<TppScript>>, Vec<String>) {
    let dir = std::path::Path::new("scripts");
    let _ = std::fs::create_dir_all(dir);
    let mut scripts: Vec<std::sync::Arc<TppScript>> = Vec::new();
    let mut errors = Vec::new();

    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return (scripts, errors);
    };
    let mut paths = Vec::new();
    for entry in read_dir.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("tpp") {
            paths.push(p);
        }
    }
    paths.sort();

    for (idx, path) in paths.iter().enumerate() {
        let Ok(src) = std::fs::read_to_string(path) else {
            continue;
        };
        match parse_tpp(&src, idx) {
            Ok(script) => {
                let arc = std::sync::Arc::new(script);
                if let Some(pos) = scripts.iter().position(|s| s.name == arc.name) {
                    scripts[pos] = arc;
                } else {
                    scripts.push(arc);
                }
            }
            Err(e) => {
                let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
                errors.push(format!("{}: {}", fname, e));
            }
        }
    }
    (scripts, errors)
}

pub fn starter_template(name: &str) -> String {
    format!(
        r#"ai "{}" {{
    color = #4ECDC4
    archetype = "Custom"

    // Declarative tuning (also used for organic fortification geometry)
    workers = 6
    planes = 2
    turrets = 3
    walls = 14
    bonus_extra = 15

    // Dynamic rules evaluated top-to-bottom every AI tick
    when timer < 12.5 {{
        reserve quota * 1.05
    }}
    when timer >= 12.5 and timer < 20 {{
        reserve quota * 0.45
    }}

    when cycle >= 2 and base_under_attack and res >= 45 {{
        build soldier
        stop
    }}

    when workers == 0 and res >= 25 {{
        build worker
        stop
    }}

    when workers < 6 and spendable >= 25 {{
        build worker
    }}

    when cycle >= 2 and soldiers >= 2 and turrets < 3 and power_used >= power_cap and spendable >= 65 {{
        build reactor
    }}

    when cycle >= 2 and turrets < 3 and power_used < power_cap and spendable >= 55 {{
        build turret
    }}

    when cycle >= 2 and walls < 14 and spendable >= 15 {{
        build wall
    }}

    when cycle >= 2 and planes < 2 and soldiers >= 2 and spendable >= 75 {{
        build plane
    }}

    when cycle >= 2 and soldiers < 8 and spendable >= 45 {{
        build soldier
    }}
}}
"#,
        name
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_ctx() -> TppContext {
        TppContext {
            cycle: 3.0,
            timer: 10.0,
            quota: 300.0,
            res: 400.0,
            spendable: 100.0,
            reserve: 300.0,
            workers: 4.0,
            soldiers: 3.0,
            planes: 1.0,
            turrets: 1.0,
            reactors: 1.0,
            walls: 6.0,
            doors: 1.0,
            houses: 0.0,
            enemies: 2.0,
            defenders: 1.0,
            enemy_near: true,
            base_hp: 400.0,
            base_max_hp: 500.0,
            base_under_attack: false,
            rewards: 1.0,
            quiet: false,
            power_used: 1.0,
            power_cap: 2.0,
            alive_factions: 4.0,
            win_mode: false,
            house_income: 0.0,
            total_mined: 500.0,
        }
    }

    #[test]
    fn parses_and_evaluates_tpp_rules() {
        let src = r#"
        ai "Test Bot" {
            color = #FF8800
            archetype = "Tester"
            workers = 7
            walls = 16

            when timer < 12.5 {
                reserve quota * 1.1
            }
            when workers < 6 and res >= worker_cost {
                build worker
            }
            when cycle >= 2 and power_used < power_cap and spendable >= 55 {
                build turret
                air assault
            }
        }
        "#;
        let script = parse_tpp(src, 0).expect("script should parse");
        assert_eq!(script.name, "Test Bot");
        assert_eq!(script.archetype, "Tester");
        assert_eq!(script.profile.target_workers, 7);
        assert_eq!(script.profile.max_walls, 16);

        let mut ctx = sample_ctx();
        let d = script.eval(&mut ctx);
        assert_eq!(d.reserve_override, Some(330.0));
        assert_eq!(d.unit_build, Some(UnitKind::Worker));
        assert_eq!(d.building_build, Some(BuildingKind::Turret));
        assert_eq!(d.air_mode, Some(TppAirMode::Assault));
    }

    #[test]
    fn reports_syntax_error_with_line_number() {
        let bad = "ai \"Bad\" {\n  unknown_prop = 5\n}";
        let err = parse_tpp(bad, 0).unwrap_err();
        assert!(err.contains("Line 2"), "unexpected error: {}", err);
    }

    #[test]
    fn math_precedence_and_div_by_zero_safe() {
        let src = r#"
        ai "Math" {
            when (10 / 0) == 0 and max(2, 5) == 5 and min(3, 1) == 1 and clamp(9, 0, 4) == 4 {
                build worker
            }
        }
        "#;
        let script = parse_tpp(src, 1).expect("should parse");
        let mut ctx = sample_ctx();
        let d = script.eval(&mut ctx);
        assert_eq!(d.unit_build, Some(UnitKind::Worker));
    }

    #[test]
    fn starter_scripts_parse_and_run_headless_match() {
        let eco_src = std::fs::read_to_string("scripts/titan_eco.tpp")
            .expect("titan_eco.tpp should exist");
        let air_src = std::fs::read_to_string("scripts/sky_blitz.tpp")
            .expect("sky_blitz.tpp should exist");
        let eco = std::sync::Arc::new(parse_tpp(&eco_src, 0).expect("titan_eco should parse"));
        let air = std::sync::Arc::new(parse_tpp(&air_src, 1).expect("sky_blitz should parse"));

        let entries = vec![(0, Some(eco)), (1, Some(air))];
        let mut st = crate::game::GameState::new_for_benchmark(202607, 28, &entries);
        for _ in 0..300 {
            st.step_headless(1.0 / 30.0);
        }
        assert!(st.sim_time > 9.0);
        assert!(st.players[0].total_mined > 0.0);
        assert!(st.players[1].total_mined > 0.0);
    }
}
