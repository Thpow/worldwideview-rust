# Public EV Charging Stations — EVSE Public Charging Stations 080723

WorldWideView Rust data-source package for `arcgis.3d6352112603.l1`.

ArcGIS FeatureServer layer 'EVSE Public Charging Stations 080723' from 'Public EV Charging Stations'. [Source Data] This layer displays the location of electric vehicle charging stations across the State of Washington. Data is from the US Department of Energy's National Renewable Energy Laboratory (NREL) and is updated daily from the feature service maintained by ESRI's Living Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d6352112603498094aa694e7888ae86
- Service: https://services6.arcgis.com/tboeqGwETr5ppr5Q/arcgis/rest/services/WA_EV_Publicly_Available/FeatureServer
- Layer: `EVSE Public Charging Stations 080723` (`esriGeometryPoint`)
- Owner: `Timmons@WACOM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
