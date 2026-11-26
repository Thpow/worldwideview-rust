# Yosemite National Park - HydroMet Stations — Hydromet Stations (Yosemite)

WorldWideView Rust data-source package for `arcgis.f0cfa71dacfa.l0`.

ArcGIS FeatureServer layer 'Hydromet Stations (Yosemite)' from 'Yosemite National Park - HydroMet Stations'. Hydrometeorological (HydroMet) station locations for all stations that appear on the current conditions map of the Yosemite Observer Physical Sciences Dashboard. HydroMet Station Sensor Data can be joined to locations via the FEATUREID column. HydroMet stations provide real-time data on weather metrics such as: snow depth, precipitation, solar radi

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f0cfa71dacfa4c1cbed82b45c4731e25
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/YOSE_HYDRO_HydroMetStations_pt/FeatureServer
- Layer: `Hydromet Stations (Yosemite)` (`esriGeometryPoint`)
- Owner: `YOSE_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
