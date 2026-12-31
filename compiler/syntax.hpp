#include "utils.hpp"

union parenthetical {
	char *identifier;
	usize literal;
};

union unary_union {
	struct unary_exp *unary;
	union parenthetical *paren;
};

struct unary_exp {
	union unary_union;
	char op;
};

struct mult_expr {
	struct mult_expr *left;
	union unary_expr *right;
};

struct add_expr {
	struct add_expr *left;
	struct mult_expr *right;
	char op;
};

struct shift_expr {
	struct shift_expr *left;
	struct add_expr *right;
	char op[2];
};
