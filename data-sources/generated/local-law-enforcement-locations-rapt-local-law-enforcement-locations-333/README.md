# Local Law Enforcement Locations RAPT — Local Law Enforcement Locations

WorldWideView Rust data-source package for `arcgis.333a74c8e9c6.l0`.

ArcGIS FeatureServer layer 'Local Law Enforcement Locations' from 'Local Law Enforcement Locations RAPT'. This feature class/ shapefile contains law enforcement agencies as defined by the US Department of Justice - Bureau of Justice Statistics for the Homeland Infrastructure Foundation-Level Data (HIFLD) database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=333a74c8e9c64cb6870689d31e8836af
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/Local_Law_Enforcement_Locations_RAPT/FeatureServer
- Layer: `Local Law Enforcement Locations` (`esriGeometryPoint`)
- Owner: `FEMA_HQ_Preparedness_NIC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
