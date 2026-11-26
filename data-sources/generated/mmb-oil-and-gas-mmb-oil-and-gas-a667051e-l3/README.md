# MMB Oil and Gas

WorldWideView Rust data-source package for `arcgis.a667051e6909.l3`.

ArcGIS FeatureServer layer 'MMB Oil and Gas' from 'MMB Oil and Gas'. Sub-surface trust land acreage owned and managed for oil & gas production by the Minerals Management Bureau within the DNRC Trust Lands Division.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a667051e69094b938806600237de4752
- Service: https://services2.arcgis.com/DRQySz3VhPgOv7Bo/arcgis/rest/services/MMB_Oil_and_Gas/FeatureServer
- Layer: `MMB Oil and Gas` (`esriGeometryPolygon`)
- Owner: `MontanaDNRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
