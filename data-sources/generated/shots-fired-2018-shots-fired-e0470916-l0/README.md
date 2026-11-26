# Shots Fired 2018 — Shots Fired

WorldWideView Rust data-source package for `arcgis.e0470916a7f1.l0`.

ArcGIS FeatureServer layer 'Shots_Fired' from 'Shots_Fired_2018'. Gunfire Activity for the Minneapolis Police Department. Please note that the Reported_Date times shown are in UTC time (not local time).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e0470916a7f14af391d74213fb38b06f
- Service: https://services.arcgis.com/afSMGVsC7QlRK1kZ/arcgis/rest/services/Shots_Fired_CurrentYear/FeatureServer
- Layer: `Shots_Fired` (`esriGeometryPoint`)
- Owner: `City_of_Minneapolis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
