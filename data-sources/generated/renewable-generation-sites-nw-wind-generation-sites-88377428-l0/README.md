# Renewable Generation Sites — NW Wind Generation Sites

WorldWideView Rust data-source package for `arcgis.883774288062.l0`.

ArcGIS FeatureServer layer 'NW Wind Generation Sites' from 'Renewable_Generation_Sites'. General locations of existing and proposed renewable generation sites in the BPA Service Area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=88377428806244b1b16ab21bd1f5df70
- Service: https://services3.arcgis.com/Iz3chmSt4P7oOoZy/arcgis/rest/services/Renewable_Generation_Sites/FeatureServer
- Layer: `NW Wind Generation Sites` (`esriGeometryPoint`)
- Owner: `BPA_Publish`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
