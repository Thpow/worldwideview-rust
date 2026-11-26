# King County PSAP Boundaries — PSAP Boundary

WorldWideView Rust data-source package for `arcgis.e5a19e0f9e88.l0`.

ArcGIS FeatureServer layer 'PSAP_Boundary' from 'King County PSAP Boundaries'. Public Safety Answering Point boundary polygons for King County, Washington, with related routing and agency attributes for emergency call handling.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5a19e0f9e88446caee43c403f019555
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/King_County_PSAP_Boundaries/FeatureServer
- Layer: `PSAP_Boundary` (`esriGeometryPolygon`)
- Owner: `torresev_kingcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
