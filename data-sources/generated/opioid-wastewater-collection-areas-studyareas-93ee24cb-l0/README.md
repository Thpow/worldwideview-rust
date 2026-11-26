# Opioid Wastewater Collection Areas — StudyAreas

WorldWideView Rust data-source package for `arcgis.93ee24cbf945.l0`.

ArcGIS FeatureServer layer 'StudyAreas' from 'Opioid Wastewater Collection Areas'. Feature layer shows wastewater collection areas in the City of Tempe with related wastewater testing results, which is continually updated.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=93ee24cbf945405c8469742555670fc5
- Service: https://services.arcgis.com/lQySeXwbBg53XWDi/arcgis/rest/services/Wastewater_Study_Areas/FeatureServer
- Layer: `StudyAreas` (`esriGeometryPolygon`)
- Owner: `TempeData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
