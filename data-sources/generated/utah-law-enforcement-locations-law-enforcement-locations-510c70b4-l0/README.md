# Utah Law Enforcement Locations

WorldWideView Rust data-source package for `arcgis.510c70b47185.l0`.

ArcGIS FeatureServer layer 'law_enforcement_locations' from 'Utah Law Enforcement Locations'. Utah Law Enforcement Locations contains facilities where law enforcement officers are regularly based or stationed. Law enforcement agencies may include municipal police, county sheriffs, school police, and federal law enforcement agencies. Additionally, this dataset includes departments within non-law enforcement federal agencies charged with law 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=510c70b471854ef5bd9a8d4f4b944dea
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/society_law_enforcement_locations/FeatureServer
- Layer: `law_enforcement_locations` (`esriGeometryPoint`)
- Owner: `UtahAGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
