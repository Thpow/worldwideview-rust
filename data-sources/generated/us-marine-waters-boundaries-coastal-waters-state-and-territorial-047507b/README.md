# US Marine Waters Boundaries — Coastal Waters (State and Territorial)

WorldWideView Rust data-source package for `arcgis.047507bef958.l0`.

ArcGIS FeatureServer layer 'Coastal Waters (State and Territorial)' from 'US_Marine_Waters_Boundaries'. Custom dataset developed by NOAA's MPA Center to support analysis of marine protected areas coverage throughout the U.S. Dataset was compiled through integration of NOAA's moderate resolution shoreline merged with the US EEZ maritime limits and edited to include coastal bays and estuaries and the Great Lakes. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=047507bef9584707b1761561551af36e
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/US_Marine_Waters_Boundaries/FeatureServer
- Layer: `Coastal Waters (State and Territorial)` (`esriGeometryPolygon`)
- Owner: `MPA_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
