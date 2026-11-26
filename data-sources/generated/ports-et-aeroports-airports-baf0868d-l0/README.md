# Ports et Aeroports — AirPorts

WorldWideView Rust data-source package for `arcgis.baf0868dd875.l0`.

ArcGIS FeatureServer layer 'AirPorts' from 'Ports et Aeroports'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=baf0868dd87547eba7cce8a1bbd269d0
- Service: https://services.arcgis.com/5T5nSi527N4F7luB/arcgis/rest/services/Ports_et_Aeroports/FeatureServer
- Layer: `AirPorts` (`esriGeometryPoint`)
- Owner: `ngomr@who.int_WHO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
