package main

import (
	"errors"
	"fmt"
	"io"
	"log"
	"time"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"
	"gorm.io/gorm/logger"
	"gorm.io/gorm/schema"
	"gorm.io/gorm/utils/tests"
)

type company struct {
	ID   int
	Name string
}

type user struct {
	gorm.Model
	Name      string `gorm:"size:40;uniqueIndex"`
	Age       *int   `gorm:"default:18"`
	CompanyID int
	Company   company
	Orders    []order `gorm:"foreignKey:Buyer"`
	Notes     string  `gorm:"-"`
}

func (u *user) BeforeCreate(tx *gorm.DB) error {
	if u.Name == "" {
		return errors.New("no name")
	}
	return nil
}

type order struct {
	ID    uint
	Buyer uint
	Price float64 `gorm:"column:cost"`
}

func (order) TableName() string { return "shop_orders" }

func adult(db *gorm.DB) *gorm.DB { return db.Where("age >= ?", 18) }

func main() {
	at := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	db, err := gorm.Open(tests.DummyDialector{}, &gorm.Config{DryRun: true, NowFunc: func() time.Time { return at }, Logger: logger.New(log.New(io.Discard, "", 0), logger.Config{})})
	if err != nil {
		panic(err)
	}
	show := func(tx *gorm.DB) {
		fmt.Println(tx.Statement.SQL.String(), len(tx.Statement.Vars), tx.Error)
		if tx.Error == nil {
			fmt.Println("  ", tx.Dialector.Explain(tx.Statement.SQL.String(), tx.Statement.Vars...))
		}
	}
	age := 30
	show(db.Create(&user{Name: "ann", Age: &age, CompanyID: 2}))
	show(db.Create(&user{}))
	show(db.Omit(clause.Associations).Create(&[]order{{Buyer: 1, Price: 1.5}, {Buyer: 2, Price: 2}}))
	show(db.First(&user{}, 10))
	show(db.Scopes(adult).Where("name LIKE ?", "a%").Or(db.Where("age IS NULL").Where("name = @n", map[string]any{"n": "bob"})).Order("age desc, name").Limit(3).Offset(6).Find(&[]user{}))
	show(db.Where(&user{Name: "ann"}).Not("id IN ?", []int{1, 2}).Select("name", "age").Find(&[]user{}))
	show(db.Model(&user{}).Joins("Company").Where(clause.Gt{Column: "users.id", Value: 5}).Find(&[]user{}))
	show(db.Model(&order{}).Select("buyer, sum(cost) as total").Group("buyer").Having("sum(cost) > ?", 10).Find(&[]map[string]any{}))
	show(db.Model(&user{Model: gorm.Model{ID: 3}}).Updates(map[string]any{"name": "new", "age": gorm.Expr("age + ?", 1)}))
	show(db.Model(&user{}).Where("id = ?", 3).Update("name", "x"))
	show(db.Model(&user{}).Update("name", "everyone"))
	show(db.Delete(&user{}, 4))
	show(db.Unscoped().Where("name = ?", "x").Delete(&user{}))
	show(db.Clauses(clause.OnConflict{Columns: []clause.Column{{Name: "id"}}, DoUpdates: clause.AssignmentColumns([]string{"cost"})}).Create(&order{ID: 1, Price: 3}))
	show(db.Raw("select ? + ?", 1, "two").Scan(&struct{}{}))
	show(db.Where("id = (?)", db.Model(&order{}).Select("max(buyer)")).Find(&user{}))
	s := db.Model(&user{}).Find(&user{}).Statement.Schema
	for _, f := range s.Fields {
		fmt.Println(f.Name, f.DBName, f.DataType, f.Size, f.PrimaryKey, f.HasDefaultValue)
	}
	for name, r := range s.Relationships.Relations {
		if name == "Orders" {
			fmt.Println(r.Type, r.FieldSchema.Table, r.References[0].ForeignKey.DBName)
		}
	}
	for _, i := range s.ParseIndexes() {
		fmt.Println(i.Name, i.Class, i.Fields[0].DBName)
	}
	fmt.Println(schema.NamingStrategy{TablePrefix: "t_"}.TableName("HTTPServerLog"), schema.NamingStrategy{}.ColumnName("", "UserIDOf"))
}
