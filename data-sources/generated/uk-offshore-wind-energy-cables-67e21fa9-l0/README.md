# UK Offshore Wind Energy — Cables

WorldWideView Rust data-source package for `arcgis.67e21fa9b613.l0`.

ArcGIS FeatureServer layer 'Cables' from 'UK Offshore Wind Energy'. Downloaded data from May 2017, includes planned and operational wind farms offshore.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67e21fa9b6134031a20e41ff4784203c
- Service: https://services.arcgis.com/XSeYKQzfXnEgju9o/arcgis/rest/services/UK_Offshore_Wind_Energy/FeatureServer
- Layer: `Cables` (`esriGeometryPolygon`)
- Owner: `Katie_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
