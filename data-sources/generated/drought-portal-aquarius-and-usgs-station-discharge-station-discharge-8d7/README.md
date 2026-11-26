# Drought Portal Aquarius and USGS Station Discharge

WorldWideView Rust data-source package for `arcgis.8d7ef7991a0f.l0`.

ArcGIS FeatureServer layer 'station_discharge' from 'Drought Portal Aquarius and USGS Station Discharge'. Hydrometric data for selected stations in BC (Aquarius) and Washington State (USGS). Discharge (m3/s) maximum, minimum and median for the previous day (PST). Updated daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d7ef7991a0f4a728cf28832b8566f21
- Service: https://services6.arcgis.com/ubm4tcTYICKBpist/arcgis/rest/services/Drought_Portal_Aquarius_and_USGS_Station_Discharge_view/FeatureServer
- Layer: `station_discharge` (`esriGeometryPoint`)
- Owner: `PX.SCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
