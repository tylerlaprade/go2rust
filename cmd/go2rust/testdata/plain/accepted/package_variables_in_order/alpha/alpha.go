package alpha

import "example.org/p_package_variables_in_order/beta"

var Name = beta.Say("alpha after " + beta.Name)
