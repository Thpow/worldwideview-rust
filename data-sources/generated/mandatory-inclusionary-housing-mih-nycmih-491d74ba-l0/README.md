# Mandatory Inclusionary Housing (MIH) — nycmih

WorldWideView Rust data-source package for `arcgis.491d74ba82c2.l0`.

ArcGIS FeatureServer layer 'nycmih' from 'Mandatory Inclusionary Housing (MIH)'. The Mandatory Inclusionary Housing Program was adopted in 2016 to encourage the creation of housing for families at a range of incomes in areas planned for housing growth. When actions of the Commission significantly increase residential density, the City Planning Commission and the City Council will apply one or more options to require affordable 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=491d74ba82c24b218ffcd79d66f71d62
- Service: https://services5.arcgis.com/GfwWNkhOj9bNBqoJ/arcgis/rest/services/nycmih/FeatureServer
- Layer: `nycmih` (`esriGeometryPolygon`)
- Owner: `DCP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
