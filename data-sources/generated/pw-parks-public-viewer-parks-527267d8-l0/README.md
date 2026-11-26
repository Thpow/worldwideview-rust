# PW Parks Public Viewer — Parks

WorldWideView Rust data-source package for `arcgis.527267d85b8d.l0`.

ArcGIS FeatureServer layer 'Parks' from 'PW Parks Public Viewer'. This layer shows the Parks of the City of Gig Harbor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=527267d85b8d49e78cd3e818d6cd8145
- Service: https://services3.arcgis.com/FjNT4j1knnY5Wsw5/arcgis/rest/services/Parks_Public_Viewer/FeatureServer
- Layer: `Parks` (`esriGeometryPolygon`)
- Owner: `simmonsm_GigHarbor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
