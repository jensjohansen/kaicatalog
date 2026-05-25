package models

type Metadata struct {
	Name           string `json:"name"`
	Version        string `json:"version"`
	CatalogVersion string `json:"catalogVersion"`
}

type Upstream struct {
	Repository      string `json:"repository"`
	UpstreamVersion string `json:"upstreamVersion"`
	License         string `json:"license"`
}

type KaigentsPosture struct {
	Classification       string `json:"classification"`
	ClassificationReason string `json:"classificationReason,omitempty"`
}

type Security struct {
	ReviewStatus       string   `json:"reviewStatus"`
	ReviewDate         string   `json:"reviewDate,omitempty"`
	ReviewNotes        string   `json:"reviewNotes,omitempty"`
	CredentialHandling string   `json:"credentialHandling,omitempty"`
	NetworkAccess      []string `json:"networkAccess,omitempty"`
}

type Spec struct {
	DisplayName     string          `json:"displayName"`
	Description     string          `json:"description"`
	Category        string          `json:"category"`
	Tags            []string        `json:"tags,omitempty"`
	RuntimePosture  string          `json:"runtimePosture"`
	Upstream        Upstream        `json:"upstream"`
	KaigentsPosture KaigentsPosture `json:"kaigentsPosture"`
	Security        Security        `json:"security"`
}

type McpCatalogEntry struct {
	ID         string   `json:"id,omitempty" gorethink:"id,omitempty"`
	ApiVersion string   `json:"apiVersion"`
	Kind       string   `json:"kind"`
	Metadata   Metadata `json:"metadata"`
	Spec       Spec     `json:"spec"`
	Manifest   string   `json:"manifest,omitempty"`
}
