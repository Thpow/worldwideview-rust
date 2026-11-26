# BOG Wells

WorldWideView Rust data-source package for `arcgis.d02660eb6ef9.l1`.

ArcGIS FeatureServer layer 'BOG Wells' from 'BOG Wells'. Oil and Gas wells in the state of Montana administered by the DNRC Board of Oil & Gas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d02660eb6ef942a397e46933b2af1ab6
- Service: https://services2.arcgis.com/DRQySz3VhPgOv7Bo/arcgis/rest/services/BOG_Wells/FeatureServer
- Layer: `BOG Wells` (`esriGeometryPoint`)
- Owner: `MontanaDNRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
