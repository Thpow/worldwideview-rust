# Port of Cork AIS 40GEO Feed — vessels

WorldWideView Rust data-source package for `arcgis.b1c4314e543a.l0`.

ArcGIS FeatureServer layer 'vessels' from 'Port of Cork AIS 40GEO Feed'. Real time AIS feed of best available data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1c4314e543a44f999d298234d32583d
- Service: https://utility.arcgis.com/usrsvcs/servers/b1c4314e543a44f999d298234d32583d/rest/services/geoiot/port-of-cork/FeatureServer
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
