# GHCND last snow popup data

WorldWideView Rust data-source package for `arcgis.4cef106495b0.l0`.

ArcGIS FeatureServer layer 'GHCND_last_snow_popup_data' from 'GHCND last snow popup data'. These features contain data for the latest date on which measurable snow was recorded at thousands of U.S. weather stations during their period of operation, based on data from the Global Historical Climatology Network (GHCN) at NOAA NCEI.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4cef106495b041fdbaa134fa0ade823a
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/GHCND_last_snow_popup_data/FeatureServer
- Layer: `GHCND_last_snow_popup_data` (`esriGeometryPoint`)
- Owner: `oar.cee_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
