# Viewability — eclipse2024 3hr Climatology

WorldWideView Rust data-source package for `arcgis.6d330031bc7d.l0`.

ArcGIS FeatureServer layer 'eclipse2024_3hrClimatology' from 'Viewability'. Data provided by NOAA's NCEI and NASA to evaluate cloud, temperature, humidity, and windchill climatological conditions at the time of the solar eclipse overpass. NCEI's hourly climate normals are based on the most recent 1991 to 2020 period.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d330031bc7d40f9b0aef7860867f240
- Service: https://services1.arcgis.com/aT1T0pU1ZdpuDk1t/arcgis/rest/services/eclipse2024_3hrClimatology/FeatureServer
- Layer: `eclipse2024_3hrClimatology` (`esriGeometryPoint`)
- Owner: `rdleepe2_NCSU3`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
