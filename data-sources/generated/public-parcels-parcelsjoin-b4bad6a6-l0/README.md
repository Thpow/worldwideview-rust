# Public Parcels — ParcelsJoin

WorldWideView Rust data-source package for `arcgis.b4bad6a66ee5.l0`.

ArcGIS FeatureServer layer 'ParcelsJoin' from 'Public Parcels'. This service provides detailed parcel-level data including property classifications, ownership, market valuations, and zoning for Bismarck, North Dakota.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4bad6a66ee54d6b8e24a2b009aefcf0
- Service: https://services1.arcgis.com/XxHmL09eFqJWI0gE/arcgis/rest/services/ParcelsPublic/FeatureServer
- Layer: `ParcelsJoin` (`esriGeometryPolygon`)
- Owner: `BismarckGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
