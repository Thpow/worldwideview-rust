# Baltimore City Roads — MDOT Know Your Roads

WorldWideView Rust data-source package for `arcgis.c06d2e7193e2.l0`.

ArcGIS FeatureServer layer 'MDOT Know Your Roads' from 'Baltimore City Roads'. Baltimore City Maintained Roads

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c06d2e7193e24403a5ed590d52003491
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/Baltimore_City_Maintained_Roads/FeatureServer
- Layer: `MDOT Know Your Roads` (`esriGeometryPolyline`)
- Owner: `MDOTSHA.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
