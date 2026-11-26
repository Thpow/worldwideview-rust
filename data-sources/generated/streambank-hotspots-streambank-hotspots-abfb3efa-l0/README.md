# Streambank Hotspots

WorldWideView Rust data-source package for `arcgis.abfb3efabb84.l0`.

ArcGIS FeatureServer layer 'Streambank_Hotspots' from 'Streambank Hotspots'. This layer contains general location points for identified streambank stabilization "hotspots", or locations, in Kansas. This information is used to target streambank stabilization and riparian restoration efforts toward high priority stream reaches within the watershed above the reservoir.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=abfb3efabb844417a42037947f4a7ebb
- Service: https://services1.arcgis.com/q2CglofYX6ACNEeu/arcgis/rest/services/Hotspots_All_2015/FeatureServer
- Layer: `Streambank_Hotspots` (`esriGeometryPolygon`)
- Owner: `ks_wateroffice`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
