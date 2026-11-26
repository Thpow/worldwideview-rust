# EFire 2 Production Public view — Origins

WorldWideView Rust data-source package for `arcgis.9f2432b5b46a.l0`.

ArcGIS FeatureServer layer 'Origins' from 'EFire_2_Production_Public_view'. EFire 2.0 production version public view of wildfire point incidents, used for the public version daily fire report.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9f2432b5b46a4493a557941df93c9d76
- Service: https://services6.arcgis.com/iQxzOWEp1MXm2FTa/arcgis/rest/services/EFire_2_Production_Public_view/FeatureServer
- Layer: `Origins` (`esriGeometryPoint`)
- Owner: `a052881@wv.gov_WVDOF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
