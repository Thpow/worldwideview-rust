# Geothermal Wells Alaska — geothermal wells

WorldWideView Rust data-source package for `arcgis.62a07ce22d86.l0`.

ArcGIS FeatureServer layer 'geothermal_wells' from 'Geothermal Wells Alaska'. Alaska is geothermally active with 97 known thermal springs. It is one of eight states generating electricity from geothermal energy. Alaska's first geothermal power plant at Chena Hot Springs has a generating capacity of 730 kilowatts and began operation in 2006.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=62a07ce22d864c349af6e475877dbcc4
- Service: https://geoportal.dggs.dnr.alaska.gov/arcgis/rest/services/Hosted/geothermal_wells_public/FeatureServer
- Layer: `geothermal_wells` (`esriGeometryPoint`)
- Owner: `ggs_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
