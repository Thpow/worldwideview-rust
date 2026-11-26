# PCS MAP — EV Charging Stations

WorldWideView Rust data-source package for `arcgis.c2e6a2b5274a.l1`.

ArcGIS FeatureServer layer 'EV Charging Stations' from 'PCS MAP_WFL1'. Pomona college map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c2e6a2b5274a4464b1125f379e4c4054
- Service: https://services.arcgis.com/o6oETlrWetREI1A2/arcgis/rest/services/PCS_MAP_WFL1/FeatureServer
- Layer: `EV Charging Stations` (`esriGeometryPoint`)
- Owner: `ashlee_robinson@redlands.edu_univredlands`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
