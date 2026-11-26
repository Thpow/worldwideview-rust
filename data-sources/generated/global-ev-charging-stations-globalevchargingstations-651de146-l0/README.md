# Global EV Charging Stations

WorldWideView Rust data-source package for `arcgis.651de1468414.l0`.

ArcGIS FeatureServer layer 'GlobalEVChargingStations' from 'Global EV Charging Stations'. This point feature contains geographic and attribute information for the purposes of depicting the locations of Northeastern University's Amenities - EV Charging Stations on Northeastern campuses. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=651de14684144bd8bd2ae53055d44266
- Service: https://services5.arcgis.com/S8KZ4xiwVgqpYP63/arcgis/rest/services/GlobalEVChargingStations/FeatureServer
- Layer: `GlobalEVChargingStations` (`esriGeometryPoint`)
- Owner: `pref.gis.support`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
