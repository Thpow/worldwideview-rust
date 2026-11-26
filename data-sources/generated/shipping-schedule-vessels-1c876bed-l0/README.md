# Shipping Schedule — vessels

WorldWideView Rust data-source package for `arcgis.1c876bed7566.l0`.

ArcGIS FeatureServer layer 'vessels' from 'Shipping Schedule'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c876bed756644a1b7916b0107d01cd8
- Service: https://utility.arcgis.com/usrsvcs/servers/1c876bed756644a1b7916b0107d01cd8/rest/services/geoiot/port-of-cork-movements/FeatureServer
- Layer: `vessels` (`esriGeometryPoint`)
- Owner: `aoriordan@portofcork.ie_portofcork`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
