# Bridges TDA — Bridges (Bridgeno)

WorldWideView Rust data-source package for `arcgis.c3a5f30f3dc8.l0`.

ArcGIS FeatureServer layer 'Bridges (BRIDGENO)' from 'Bridges_TDA'. The Bridges feature class shows the location of bridges as derived from event mapping Feature 258, characteristic BRIDGENO from the FDOT Roadway Characteristics Inventory data. This data represents the information collected and reported as of the most recent inventory performed and may not reflect the current conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3a5f30f3dc843358be0c3ad251674ae
- Service: https://services1.arcgis.com/O1JpcwDW8sjYuddV/arcgis/rest/services/Bridges_TDA/FeatureServer
- Layer: `Bridges (BRIDGENO)` (`esriGeometryPolyline`)
- Owner: `mark.welsh_fdot9`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
