# Pumping Stations — Pump Stations Project

WorldWideView Rust data-source package for `arcgis.c53934f1c417.l2`.

ArcGIS FeatureServer layer 'PumpStationsProject' from 'Pumping Stations'. Point layer depicting the locations of AlexRenew and Fairfax County pumping stations that direct wastewater flows to AlexRenew's treatment plant.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c53934f1c4174c34899ed8ea585a0000
- Service: https://services8.arcgis.com/gPxDs3sbKpglnSk7/arcgis/rest/services/Pumping_Stations/FeatureServer
- Layer: `PumpStationsProject` (`esriGeometryPoint`)
- Owner: `dorothy.punderson_alexrenew`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
