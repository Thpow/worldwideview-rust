# California Fire Perimeters 2021 — Other burns

WorldWideView Rust data-source package for `arcgis.3f7b0c76a05a.l0`.

ArcGIS FeatureServer layer 'Other burns' from 'California Fire Perimeters 2021'. This layer contains the fire perimeters for 2020 for California. Perimeters are sourced from the Fire and Resource Assessment Program (FRAP) and are updated after the end of each calendar year.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f7b0c76a05a4f6995f9759cd41c0215
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/California_Fire_Perimeters_2021/FeatureServer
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
