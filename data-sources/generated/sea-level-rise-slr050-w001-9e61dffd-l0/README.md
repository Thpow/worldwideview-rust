# Sea Level Rise — Slr050 W001

WorldWideView Rust data-source package for `arcgis.9e61dffddf01.l0`.

ArcGIS FeatureServer layer 'SLR050_W001' from 'Sea_Level_Rise'. Exposure to .5 meters (SLR050_W001), 1 meter (SLR100_W001), and 1.75 meters (SLR175_W001) Sea Level Rise. Sea Level Rise Impacts to the Caltrans State Highway System.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9e61dffddf01462ba5291d19635676c6
- Service: https://services1.arcgis.com/8CpMUd3fdw6aXef7/arcgis/rest/services/Sea_Level_Rise/FeatureServer
- Layer: `SLR050_W001` (`esriGeometryPolyline`)
- Owner: `Caltrans.Planning`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
