# Current Annual Climatologies — Bottom Current Annual Mean

WorldWideView Rust data-source package for `arcgis.bb0d780a5632.l0`.

ArcGIS FeatureServer layer 'Bottom Current Annual Mean' from 'Current Annual Climatologies'. Current annual climatologies for surface and bottom current speed and direction. Mean and standard deviation. Derived from HYCOM + NCODA Global 1/12 deg Reanalysis, experiments 19.1 (1995-2012) and 19.0 (1992-1995), for years 1992 to 2012.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb0d780a5632497095d48151bd640bdc
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/CurrentAnnualClimatologies/FeatureServer
- Layer: `Bottom Current Annual Mean` (`esriGeometryPoint`)
- Owner: `nccos_msp_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
