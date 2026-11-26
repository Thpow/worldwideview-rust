# ACLED Conflict Events in Central America

WorldWideView Rust data-source package for `arcgis.f434b1f25da8.l0`.

ArcGIS FeatureServer layer 'ACLED_Data_2026_07_27' from 'ACLED Conflict Events in Central America'. Geocoded ACLED records of conflict and disorder events in Central America, including event timing, actors, locations, fatalities, and source information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f434b1f25da849c8835612e90459b74b
- Service: https://services3.arcgis.com/6TczvWhyxByB6sEl/arcgis/rest/services/ACLED_Data_2026_07_27/FeatureServer
- Layer: `ACLED_Data_2026_07_27` (`esriGeometryPoint`)
- Owner: `CMW722@lindenwood.edu_lindenwood`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
