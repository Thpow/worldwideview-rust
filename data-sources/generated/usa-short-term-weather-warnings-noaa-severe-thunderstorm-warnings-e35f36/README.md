# USA Short-Term Weather Warnings — NOAA Severe Thunderstorm Warnings (jmk718 msstate)

WorldWideView Rust data-source package for `arcgis.e35f36b49df1.l0`.

ArcGIS FeatureServer layer 'NOAA Severe Thunderstorm Warnings' from 'USA Short-Term Weather Warnings'. This layer presents continuously updated weather warnings for the United States based on data from NOAA's National Weather Service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e35f36b49df143d999f24b44cc7fca77
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_short_term_warnings_v1/FeatureServer
- Layer: `NOAA Severe Thunderstorm Warnings` (`esriGeometryPolygon`)
- Owner: `jmk718_msstate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
