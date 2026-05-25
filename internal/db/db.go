package db

import (
	"fmt"
	"log"

	"github.com/jensjohansen/kaicatalog/internal/models"
	r "gopkg.in/rethinkdb/rethinkdb-go.v6"
)

var session *r.Session

func Init(address, database string) error {
	var err error
	session, err = r.Connect(r.ConnectOpts{
		Address: address,
	})
	if err != nil {
		return fmt.Errorf("failed to connect to RethinkDB: %w", err)
	}

	// Ensure database exists
	_, err = r.DBCreate(database).RunWrite(session)
	if err != nil {
		log.Printf("Warning: failed to create database %s (it may already exist): %v", database, err)
	}

	// Ensure table exists
	_, err = r.DB(database).TableCreate("entries").RunWrite(session)
	if err != nil {
		log.Printf("Warning: failed to create table 'entries' (it may already exist): %v", err)
	}

	return nil
}

func GetSession() *r.Session {
	return session
}

func GetEntries(dbName string) ([]models.McpCatalogEntry, error) {
	cursor, err := r.DB(dbName).Table("entries").Run(session)
	if err != nil {
		return nil, err
	}
	defer cursor.Close()

	var entries []models.McpCatalogEntry
	err = cursor.All(&entries)
	if err != nil {
		return nil, err
	}

	return entries, nil
}

func GetEntryByID(dbName, id string) (*models.McpCatalogEntry, error) {
	cursor, err := r.DB(dbName).Table("entries").Get(id).Run(session)
	if err != nil {
		return nil, err
	}
	defer cursor.Close()

	var entry models.McpCatalogEntry
	err = cursor.One(&entry)
	if err != nil {
		if err == r.ErrEmptyResult {
			return nil, nil
		}
		return nil, err
	}

	return &entry, nil
}

func UpsertEntry(dbName string, entry models.McpCatalogEntry) error {
	_, err := r.DB(dbName).Table("entries").Insert(entry, r.InsertOpts{
		Conflict: "replace",
	}).RunWrite(session)
	return err
}
