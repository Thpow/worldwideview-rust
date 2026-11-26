# SST Annual Climatologies — SST Annual Mean

WorldWideView Rust data-source package for `arcgis.f9b230d6e281.l0`.

ArcGIS FeatureServer layer 'SST Annual Mean' from 'SST Annual Climatologies'. Sea surface temperature annual climatologies for mean, minimum, and maximum parameters. Derived from MODIS Global Level 3 data, using a 20-year interval between 1997 and 2016.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9b230d6e28143e0a19c9685df1c0312
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/SSTAnnualClimatologies/FeatureServer
- Layer: `SST Annual Mean` (`esriGeometryPolygon`)
- Owner: `nccos_msp_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
