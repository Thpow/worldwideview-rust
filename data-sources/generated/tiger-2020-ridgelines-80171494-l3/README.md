# TIGER 2020 — Ridgelines

WorldWideView Rust data-source package for `arcgis.80171494d26d.l3`.

ArcGIS FeatureServer layer 'Ridgelines' from 'TIGER_2020'. In North Carolina, decennial census data is used as the basis for drawing legislative and congressional district plans. These layers are published to assist in determination of the geographic features underlying district boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80171494d26d46da87b948b8e6271d93
- Service: https://services5.arcgis.com/gRcZqepTaRC6tVZL/arcgis/rest/services/TIGER_2020/FeatureServer
- Layer: `Ridgelines` (`esriGeometryPolyline`)
- Owner: `ncleg.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
