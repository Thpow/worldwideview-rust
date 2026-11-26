# COVID Battalions Web — GIS.Gisowner.Covid 19 Battalions

WorldWideView Rust data-source package for `arcgis.ce3602eca81b.l0`.

ArcGIS FeatureServer layer 'GIS.GISOWNER.Covid_19_Battalions' from 'COVID_Battalions_Web'. Feature service for mainting a dashboard containing count information related to COVID-19 virus. To be maintained by the health department.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce3602eca81b4a829b75829736991629
- Service: https://utility.arcgis.com/usrsvcs/servers/ce3602eca81b4a829b75829736991629/rest/services/EnvHealth/COVID_Battalions/FeatureServer
- Layer: `GIS.GISOWNER.Covid_19_Battalions` (`esriGeometryPolygon`)
- Owner: `ruffinom_ChautauquaCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
