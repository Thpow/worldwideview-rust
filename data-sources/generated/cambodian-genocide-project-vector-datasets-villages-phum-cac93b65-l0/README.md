# Cambodian Genocide Project - Vector Datasets — Villages (Phum)

WorldWideView Rust data-source package for `arcgis.cac93b658da1.l0`.

ArcGIS FeatureServer layer 'Villages (Phum)' from 'Cambodian Genocide Project - Vector Datasets'. CGEO2 is a searchable, interactive database of maps, satellite images, and detailed information on 130,000 locations across Cambodia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cac93b658da14c7796421c7179de2210
- Service: https://services1.arcgis.com/7uJv7I3kgh2y7Pe0/arcgis/rest/services/CGP_Vector_Data/FeatureServer
- Layer: `Villages (Phum)` (`esriGeometryPoint`)
- Owner: `yalemaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
