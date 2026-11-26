# Images Database — Images

WorldWideView Rust data-source package for `arcgis.44def5ce1786.l0`.

ArcGIS FeatureServer layer 'Images' from 'Images Database'. Images to date are photographs from geologic reconnaissance and field mapping projects across Idaho and into neighboring states.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44def5ce178645829b0a8f92dc5f946b
- Service: https://services.arcgis.com/WLhB60Nqwp4NnHz3/arcgis/rest/services/ImagesGeologicColors/FeatureServer
- Layer: `Images` (`esriGeometryPoint`)
- Owner: `idgeosurvey_ui_uidaho`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
