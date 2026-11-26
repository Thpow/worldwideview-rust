# Streets (aarias1@coralgables.com cggis)

WorldWideView Rust data-source package for `arcgis.8ffed7ac7d60.l23`.

ArcGIS FeatureServer layer 'Streets' from 'Streets'. Coral Gables Streets Layer to be used on the 311 Map for stacknexus.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ffed7ac7d60418d82ffd9767c4737f3
- Service: https://services1.arcgis.com/ug7Y0GY6kYE0tf0p/arcgis/rest/services/Streets/FeatureServer
- Layer: `Streets` (`esriGeometryPolyline`)
- Owner: `aarias1@coralgables.com_cggis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
