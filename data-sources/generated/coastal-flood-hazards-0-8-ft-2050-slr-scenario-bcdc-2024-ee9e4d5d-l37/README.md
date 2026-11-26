# Coastal Flood Hazards

WorldWideView Rust data-source package for `arcgis.ee9e4d5d7baa.l37`.

ArcGIS FeatureServer layer '0.8 ft (2050) SLR Scenario (BCDC 2024)' from 'Coastal Flood Hazards'. Coastal Flood Hazard data layers showing combined sea level rise induced tidal inundation (MHHW), emergent and shallow groundwater rise, and 100-year Storm Surge hazards layers based on the California Sea Level Rise Guidance (2024). These layers combine hazard data from two sources, the Adapting To Rising Tides Sea Level Rise (SLR) flood maps and U

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee9e4d5d7baa4ca4a3c6ea2a6b910227
- Service: https://services2.arcgis.com/4Z9x989NrBVrvFwm/arcgis/rest/services/RSAP_Coastal_Flood_Hazards/FeatureServer
- Layer: `0.8 ft (2050) SLR Scenario (BCDC 2024)` (`esriGeometryPolygon`)
- Owner: `bayrat_BCDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
