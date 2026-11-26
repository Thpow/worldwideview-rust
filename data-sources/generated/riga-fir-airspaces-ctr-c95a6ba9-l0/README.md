# RIGA FIR Airspaces — CTR

WorldWideView Rust data-source package for `arcgis.c95a6ba99bd8.l0`.

ArcGIS FeatureServer layer 'CTR' from 'RIGA_FIR_AIRSPACES'. Datas and airspaces

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c95a6ba99bd8405085ab6d36f9f1ab88
- Service: https://services.arcgis.com/k6qYKnqZtsY84sqK/arcgis/rest/services/RIGA_FIR_AIRSPACES/FeatureServer
- Layer: `CTR` (`esriGeometryPolygon`)
- Owner: `GPetersons`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
