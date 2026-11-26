# Wildlife Management Zones

WorldWideView Rust data-source package for `arcgis.df164d6d57ad.l0`.

ArcGIS FeatureServer layer 'Wildlife_Management_Zones' from 'Wildlife Management Zones'. The Wildlife Management Zone polygons are a representation of the zones as described in legislation. They are used for the management of wildlife in Saskatchewan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df164d6d57ad437f82c902098d06463d
- Service: https://services3.arcgis.com/zcv98lgAl8xQ04cW/arcgis/rest/services/Wildlife_Management_Zones/FeatureServer
- Layer: `Wildlife_Management_Zones` (`esriGeometryPolygon`)
- Owner: `Saskatchewan.Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
