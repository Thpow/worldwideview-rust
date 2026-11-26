# Zoning

WorldWideView Rust data-source package for `arcgis.1b99b0e8d38d.l0`.

ArcGIS FeatureServer layer 'Zoning' from 'Zoning'. This dataset is the official zoning Atlas for Hillsborough County. Zoning focuses on how land is currently being used and how it will be used in the future....

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b99b0e8d38d4a85916fb9018b8f74c1
- Service: https://services.arcgis.com/apTfC6SUmnNfnxuF/arcgis/rest/services/Zoning/FeatureServer
- Layer: `Zoning` (`esriGeometryPolygon`)
- Owner: `HillsboroughCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
