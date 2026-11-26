# EV Charging Stations (Boise GIS)

WorldWideView Rust data-source package for `arcgis.57a7dc443c5d.l0`.

ArcGIS FeatureServer layer 'EV Charging Stations' from 'EV Charging Stations'. This layer contains the publicly available electric vehicle charging stations for Ada and Canyon counties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57a7dc443c5d42b8a73163987dad8fc2
- Service: https://services1.arcgis.com/WHM6qC35aMtyAAlN/arcgis/rest/services/EV_Charging_Stations/FeatureServer
- Layer: `EV Charging Stations` (`esriGeometryPoint`)
- Owner: `Boise_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
