# DAQ Air Monitor Data — Ambient Concentrations - Current Hour

WorldWideView Rust data-source package for `arcgis.fa3e4c8432e8.l0`.

ArcGIS FeatureServer layer 'Ambient Concentrations - Current Hour' from 'DAQ_Air_Monitor_Data'. This service contains the current hourly ambient air quality concentrations for the criteria pollutants monitored by Delaware's ambient air quality monitoring network, as well as the current hourly AQI. It also includes 30 days of hourly data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fa3e4c8432e847e4a978b988ca7f70dd
- Service: https://utility.arcgis.com/usrsvcs/servers/fa3e4c8432e847e4a978b988ca7f70dd/rest/services/DNREC/DAQ_Air_Monitor_Data/FeatureServer
- Layer: `Ambient Concentrations - Current Hour` (`esriGeometryPoint`)
- Owner: `DAQ_Mark.Prettyman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
