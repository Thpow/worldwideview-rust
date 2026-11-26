# Utah Law Enforcement Boundaries: LawEnforcementBoundaries

WorldWideView Rust data-source package for `arcgis.2e29c65cc23c.l0`.

ArcGIS FeatureServer layer 'LawEnforcementBoundaries' from 'Utah Law Enforcement Boundaries'. This data was developed for the Utah Department of Public Safety Bureau of Investigations for use in planning operations throughout the State. It indicates which law enforcement agency has responsibility in a specific area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2e29c65cc23c48bd88b619a3ea218626
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/LawEnforcementBoundaries/FeatureServer
- Layer: `LawEnforcementBoundaries` (`esriGeometryPolygon`)
- Owner: `UtahAGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
