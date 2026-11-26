# Los Angeles ordinance 41 18 vers2 — School Campus Buffer

WorldWideView Rust data-source package for `arcgis.e174ac07d770.l0`.

ArcGIS FeatureServer layer 'SchoolCampusBuffer' from 'Los Angeles ordinance 41_18 vers2_WFL1'. Zones with City of Los Angeles where sleeping, sitting, etc prohibited under proposed LA city ordinance 41.18: updated to include all K-12 schools, child care facilities, college and universities, public parks, public libraries, fire hydrants, freeway on/off ramps, bridges, metro stations, driveways, homeless shelters and service providers, tunnels

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e174ac07d77044a4a3dbc8ac87234d5d
- Service: https://services7.arcgis.com/2hYXmwteFLemN5bW/arcgis/rest/services/Los_Angeles_ordinance_41_18_vers2_WFL1/FeatureServer
- Layer: `SchoolCampusBuffer` (`esriGeometryPolygon`)
- Owner: `CLShover_gisucla`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
