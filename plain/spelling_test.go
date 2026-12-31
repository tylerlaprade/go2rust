package plain

import "testing"

func TestNamesAreSpelledAsRustSpellsThem(t *testing.T) {
	for _, c := range []struct{ name, snake, upper, camel string }{
		{"userID", "user_id", "USER_ID", "UserId"},
		{"userIDs", "user_ids", "USER_IDS", "UserIds"},
		{"URLsByHost", "urls_by_host", "URLS_BY_HOST", "UrlsByHost"},
		{"HTTPServer", "http_server", "HTTP_SERVER", "HttpServer"},
		{"parseURL", "parse_url", "PARSE_URL", "ParseUrl"},
		{"IsSet", "is_set", "IS_SET", "IsSet"},
		{"sha256Sum", "sha256_sum", "SHA256_SUM", "Sha256Sum"},
		{"x1_2", "x1_2", "X1_2", "X1_2"},
		{"MAX_SIZE", "max_size", "MAX_SIZE", "MaxSize"},
		{"n", "n", "N", "N"},
		{"N", "n", "N", "N"},
		{"überLänge", "über_länge", "ÜBER_LÄNGE", "ÜberLänge"},
	} {
		if got := snakeCase(c.name); got != c.snake {
			t.Errorf("snakeCase(%s) = %s, want %s", c.name, got, c.snake)
		}
		if got := upperCase(c.name); got != c.upper {
			t.Errorf("upperCase(%s) = %s, want %s", c.name, got, c.upper)
		}
		if got := camelCase(c.name); got != c.camel {
			t.Errorf("camelCase(%s) = %s, want %s", c.name, got, c.camel)
		}
	}
}
