# EV Charging Stations (jbehunin83)

WorldWideView Rust data-source package for `arcgis.fcea607f9e5d.l0`.

ArcGIS FeatureServer layer 'Charging Stations' from 'EV_Charging_Stations'. EV Charging Stations recently installed in the Heber Valley 2021

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fcea607f9e5d4bd6984300b29b5d7465
- Service: https://services5.arcgis.com/HgHvNn7OpAPG7eoZ/arcgis/rest/services/EV_Charging_Stations/FeatureServer
- Layer: `Charging Stations` (`esriGeometryPoint`)
- Owner: `jbehunin83`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
