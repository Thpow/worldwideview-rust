# DataMap — Offsets

WorldWideView Rust data-source package for `arcgis.9de282817b06.l1`.

ArcGIS FeatureServer layer 'Offsets' from 'DataMap'. Data map for the Monte Cristo Range earthquake event page of the Nevada Earthquake Clearinghouse website.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9de282817b064033a7f3216951209cd0
- Service: https://services1.arcgis.com/vzOMEctizHS6Qg17/arcgis/rest/services/DataMap/FeatureServer
- Layer: `Offsets` (`esriGeometryPoint`)
- Owner: `jmauldin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
