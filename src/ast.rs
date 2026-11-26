#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)] 
pub enum ExprKind {
    Number(f64),
    String(String),
    Var(String),
    Binary { op: BinOp, left: Box<Expr>, right: Box<Expr> },
    Not(Box<Expr>),
    MatrixLit { rows: Vec<Vec<Expr>> },
    Transpose(Box<Expr>),
    Call { name: String, args: Vec<Expr> },
    Range { start: Box<Expr>, step: Option<Box<Expr>>, end: Box<Expr> },
    Index { target: Box<Expr>, index: Box<Expr> },
    StructAccess { object: Box<Expr>, field: String },
    CellLit { elements: Vec<Expr> },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    Add, Sub, Mul, Div, EMul, EDiv, EPow, Pow,
    Eq, Neq, Lt, Gt, Le, Ge,
    And, Or,
}

#[derive(Debug, Clone, PartialEq)] 
pub struct FunctionDef {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlotType {
    Line,
    Stem,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)] 
pub enum StmtKind {
    Assign { name: String, value: Expr },
    Expr(Expr),
    For { var: String, iter: Expr, body: Vec<Stmt> },
    While { cond: Expr, body: Vec<Stmt> },
    If { cond: Expr, then_body: Vec<Stmt>, else_body: Option<Vec<Stmt>> },
    Switch { expr: Expr, cases: Vec<(Expr, Vec<Stmt>)>, otherwise: Option<Vec<Stmt>> },
    Break,
    Continue,
    FunctionDef(FunctionDef),
    Plot {
        title: String,
        xlabel: String,
        ylabel: String,
        plot_type: PlotType,
        x: Option<Expr>,
        y: Expr,
        color: String,
        label:String,
    },
    Legend,
    Hold(bool),
    StructAssign { object: String, field: String, value: Expr },
}