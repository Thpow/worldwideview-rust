# California Fire Perimeters 2017 — Other burns

WorldWideView Rust data-source package for `arcgis.f3a9b1810c70.l0`.

ArcGIS FeatureServer layer 'Other burns' from 'California Fire Perimeters 2017'. This layer contains the fire perimeters from the previous calendar year, and those dating back to 1878, for California. Perimeters are sourced from the Fire and Resource Assessment Program (FRAP) and are updated after the end of each calendar year.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f3a9b1810c704c71b44348b8420033bb
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/California_Fire_Perimeters_2017/FeatureServer
- Layer: `Other burns` (`esriGeometryPolygon`)
- Owner: `jim_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
