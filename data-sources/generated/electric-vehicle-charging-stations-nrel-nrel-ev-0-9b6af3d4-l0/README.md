# Electric Vehicle Charging Stations - NREL — NREL EV 0

WorldWideView Rust data-source package for `arcgis.9b6af3d498bb.l0`.

ArcGIS FeatureServer layer 'NREL_EV_0' from 'Electric Vehicle Charging Stations - NREL'. This layer displays electric vehicle charging stations across the U.S. and Canada. Data is sourced from the U.S. Department of Energy's National Renewable Energy Lab (NREL) and is updated daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b6af3d498bb41d5a8fbd24f90877895
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/NREL_EV/FeatureServer
- Layer: `NREL_EV_0` (`esriGeometryPoint`)
- Owner: `stevenaviles_UO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
