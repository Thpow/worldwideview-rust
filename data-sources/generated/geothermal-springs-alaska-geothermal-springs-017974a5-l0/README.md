# Geothermal Springs Alaska — geothermal springs

WorldWideView Rust data-source package for `arcgis.017974a5bf7a.l0`.

ArcGIS FeatureServer layer 'geothermal springs' from 'Geothermal Springs Alaska'. Alaska is geothermally active with 97 known thermal springs. It is one of eight states generating electricity from geothermal energy. Alaska's first geothermal power plant at Chena Hot Springs has a generating capacity of 730 kilowatts and began operation in 2006.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=017974a5bf7a4e4ba97e250487231b48
- Service: https://geoportal.dggs.dnr.alaska.gov/arcgis/rest/services/Hosted/geothermal_springs_2/FeatureServer
- Layer: `geothermal springs` (`esriGeometryPoint`)
- Owner: `ggs_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
