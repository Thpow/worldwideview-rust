# Alpine Area — Alpinearea GEBCO2021

WorldWideView Rust data-source package for `arcgis.9c03b713441e.l0`.

ArcGIS FeatureServer layer 'Alpinearea_GEBCO2021' from 'Alpine Area'. This layer represents alpine areas in Australia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c03b713441e4b27b89a670cab6f6770
- Service: https://services-ap1.arcgis.com/ypkPEy1AmwPKGNNv/arcgis/rest/services/GEBCO_Elevation_Alpinearea/FeatureServer
- Layer: `Alpinearea_GEBCO2021` (`esriGeometryPolygon`)
- Owner: `aus_digitalatlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
