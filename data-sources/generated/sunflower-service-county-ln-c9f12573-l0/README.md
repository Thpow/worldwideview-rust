# Sunflower Service — County LN

WorldWideView Rust data-source package for `arcgis.c9f12573822a.l0`.

ArcGIS FeatureServer layer 'COUNTY_LN' from 'Sunflower_Service'. Sunflower_Service

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c9f12573822a498bb9b17af60a196218
- Service: https://services3.arcgis.com/SFuZL5t619NQWAos/arcgis/rest/services/Sunflower_Service/FeatureServer
- Layer: `COUNTY_LN` (`esriGeometryPolyline`)
- Owner: `SunflowerCountyMS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
