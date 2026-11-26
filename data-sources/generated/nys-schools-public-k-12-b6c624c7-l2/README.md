# NYS Schools — Public K-12

WorldWideView Rust data-source package for `arcgis.b6c624c740e4.l2`.

ArcGIS FeatureServer layer 'Public K-12' from 'NYS Schools'. Data received from the NYS Education Department.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b6c624c740e4476689aa60fdc4aacb8f
- Service: https://services6.arcgis.com/EbVsqZ18sv1kVJ3k/arcgis/rest/services/NYS_Schools/FeatureServer
- Layer: `Public K-12` (`esriGeometryPoint`)
- Owner: `NYSGIS_GPO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
