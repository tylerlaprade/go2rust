package factory

import api "example.com/ifaceRenamed/API"

func New() api.Display { return api.Item{N: 1} }

func Other() api.Display { return api.Item{N: 2} }
