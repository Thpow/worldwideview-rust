# Administrative Boundaries — District Municipality

WorldWideView Rust data-source package for `arcgis.104ffc404126.l0`.

ArcGIS FeatureServer layer 'District Municipality' from 'Administrative Boundaries'. This service shows the administrative boundaries within the District Municipality of Muskoka.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=104ffc4041264816a47dc75eba18c87b
- Service: https://utility.arcgis.com/usrsvcs/servers/104ffc4041264816a47dc75eba18c87b/rest/services/Boundary/Boundary_Service/FeatureServer
- Layer: `District Municipality` (`esriGeometryPolygon`)
- Owner: `dm.admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
