# ACLED Conflict Events in Asia Data

WorldWideView Rust data-source package for `arcgis.7ff4bf4ef58c.l0`.

ArcGIS FeatureServer layer 'ACLED_Data_2026_06_25' from 'ACLED Conflict Events in Asia Data'. Geocoded ACLED event records capturing conflict and disorder incidents, involved actors, locations, sources, and reported fatalities across Asia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ff4bf4ef58c4fe3a7373a61d057fe5a
- Service: https://services3.arcgis.com/6TczvWhyxByB6sEl/arcgis/rest/services/ACLED_Data_2026_06_25/FeatureServer
- Layer: `ACLED_Data_2026_06_25` (`esriGeometryPoint`)
- Owner: `CMW722@lindenwood.edu_lindenwood`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
