# Weld County Solar Restrictions — WeldCounty

WorldWideView Rust data-source package for `arcgis.6acabd70eb59.l0`.

ArcGIS FeatureServer layer 'WeldCounty' from 'Weld_County_SolarRestrictions_WFL1'. Areas within Weld County, Colorado in which commercial scale solar farm installation is unfeasible.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6acabd70eb59412f90658442e739259d
- Service: https://services5.arcgis.com/wXYNaciObHUosEnt/arcgis/rest/services/Weld_County_SolarRestrictions_WFL1/FeatureServer
- Layer: `WeldCounty` (`esriGeometryPolygon`)
- Owner: `jcarlson40`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
