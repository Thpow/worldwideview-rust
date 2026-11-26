# US Mexico Border Wall — Border Cities

WorldWideView Rust data-source package for `arcgis.a933515fbbb8.l0`.

ArcGIS FeatureServer layer 'Border Cities' from 'USMexicoBorderWall'. Roughly drawn existing and proposed border wall between U.S. and Mexico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a933515fbbb84907baba727f3927b581
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/USMexicoBorderWall/FeatureServer
- Layer: `Border Cities` (`esriGeometryPoint`)
- Owner: `GIS_Help_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
