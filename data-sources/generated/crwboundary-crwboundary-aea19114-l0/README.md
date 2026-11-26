# CRWboundary

WorldWideView Rust data-source package for `arcgis.aea19114e034.l0`.

ArcGIS FeatureServer layer 'CRWboundary' from 'CRWboundary'. REQUIRED: A summary of the intentions with which the data set was developed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aea19114e0344b8dad6731d344d944f3
- Service: https://services2.arcgis.com/Kuf0uTOqI2C0lE9a/arcgis/rest/services/CRWboundary/FeatureServer
- Layer: `CRWboundary` (`esriGeometryPolygon`)
- Owner: `jddyer3`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
