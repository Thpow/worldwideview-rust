# CO: Carbon Monoxide Maintenance Areas

WorldWideView Rust data-source package for `arcgis.8093a950bdc9.l0`.

ArcGIS FeatureServer layer 'Carbon Monoxide Maintenance Areas' from 'CO'. DO NOT USE! The Arizona Department of Environmental Quality has compiled this data as a service to our customers using information from various sources. ADEQ cannot ensure that the information is accurate, current or complete. Neither the information presented nor maps derived from them are official documents. All data are provided as is and may co

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8093a950bdc94897b51e6935da18ac8f
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/CO/FeatureServer
- Layer: `Carbon Monoxide Maintenance Areas` (`esriGeometryPolygon`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
