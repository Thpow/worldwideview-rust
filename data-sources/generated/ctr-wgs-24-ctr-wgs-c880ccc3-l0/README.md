# CTR WGS 24 — CTR WGS

WorldWideView Rust data-source package for `arcgis.c880ccc3071e.l0`.

ArcGIS FeatureServer layer 'CTR_WGS' from 'CTR_WGS_24'. update: nov zapis izjem zaradi nove regulative

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c880ccc3071e45d391c8c23ce942e882
- Service: https://services6.arcgis.com/1F2lR3M9nMUYDj5l/arcgis/rest/services/CTR_WGS_24/FeatureServer
- Layer: `CTR_WGS` (`esriGeometryPolygon`)
- Owner: `CAA_SLO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
