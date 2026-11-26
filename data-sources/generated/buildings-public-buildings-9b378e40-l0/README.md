# Buildings Public — Buildings

WorldWideView Rust data-source package for `arcgis.9b378e40a172.l0`.

ArcGIS FeatureServer layer 'Buildings' from 'Buildings Public'. This building inventory feature class contains all structures present on Lake Metroparks property. The inventory includes all publicly accessible and non-publicly accessible buildings. The inventory also includes geometry and attributes for certain i

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b378e40a1724966bb6012523ba2818e
- Service: https://services5.arcgis.com/rSEU73LH8rcqHJ12/arcgis/rest/services/Buildings_Public_2024/FeatureServer
- Layer: `Buildings` (`esriGeometryPolygon`)
- Owner: `lmpgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
