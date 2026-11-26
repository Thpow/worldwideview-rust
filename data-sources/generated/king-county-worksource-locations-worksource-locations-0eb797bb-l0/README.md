# King County WorkSource Locations

WorldWideView Rust data-source package for `arcgis.0eb797bbddf1.l0`.

ArcGIS FeatureServer layer 'WorkSource Locations' from 'King County WorkSource Locations'. This feature layer depicts WorkSource locations throughout King County, Washington.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0eb797bbddf14517a5f03692df54a021
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/WorkSourceFS/FeatureServer
- Layer: `WorkSource Locations` (`esriGeometryPoint`)
- Owner: `ralstont_kingcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
