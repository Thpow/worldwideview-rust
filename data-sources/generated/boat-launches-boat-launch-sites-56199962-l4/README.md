# Boat Launches — Boat Launch Sites

WorldWideView Rust data-source package for `arcgis.56199962d12a.l4`.

ArcGIS FeatureServer layer 'Boat Launch Sites' from 'Boat Launches'. Hand launch and trailer launch sites administered by the DEC and other entities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=56199962d12a4187b882b5b87af9d52b
- Service: https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/Boat_Launch_Sites/FeatureServer
- Layer: `Boat Launch Sites` (`esriGeometryPoint`)
- Owner: `srvDECGISPub@srv_cld.ny.gov_nysdec`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
