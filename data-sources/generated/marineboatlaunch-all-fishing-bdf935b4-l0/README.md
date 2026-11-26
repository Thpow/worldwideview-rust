# Marine Boat Launch — All Fishing

WorldWideView Rust data-source package for `arcgis.bdf935b4b875.l0`.

ArcGIS FeatureServer layer 'All_Fishing' from 'MarineBoatLaunch'. This is a summary of municipally managed boat launch facilities in Nassau and Suffolk Counties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bdf935b4b87546f89f447f2fe45c2c95
- Service: https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/MarineBoatLaunch/FeatureServer
- Layer: `All_Fishing` (`esriGeometryPoint`)
- Owner: `robert.sayers@dec.ny.gov_nysdec`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
