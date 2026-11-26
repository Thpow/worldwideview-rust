# Adopted General Plan GIS Data — Transit Transfer Points

WorldWideView Rust data-source package for `arcgis.bad34c568235.l1`.

ArcGIS FeatureServer layer 'Transit Transfer Points' from 'Adopted General Plan GIS Data'. Data used to create select figures in the General Plan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bad34c5682354798900bbae13729a3e5
- Service: https://services1.arcgis.com/r6QlyAADl0kfhp1m/arcgis/rest/services/Adopted_General_Plan_GIS_Data/FeatureServer
- Layer: `Transit Transfer Points` (`esriGeometryPoint`)
- Owner: `egagoladmin_elkmap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
