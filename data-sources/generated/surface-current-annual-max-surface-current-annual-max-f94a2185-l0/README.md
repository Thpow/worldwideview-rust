# Surface Current Annual Max

WorldWideView Rust data-source package for `arcgis.f94a21852acd.l0`.

ArcGIS FeatureServer layer 'Surface Current Annual Max' from 'Surface Current Annual Max'. Current annual maximum climatology for surface current speed and direction. Derived from HYCOM + NCODA Global 1/12 deg Reanalysis, experiments 19.1 (1995-2012) and 19.0 (1992-1995), for years 1992 to 2012.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f94a21852acd46aeb913f20dddae565b
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/SurfaceCurrentAnnualMax/FeatureServer
- Layer: `Surface Current Annual Max` (`esriGeometryPoint`)
- Owner: `nccos_msp_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
