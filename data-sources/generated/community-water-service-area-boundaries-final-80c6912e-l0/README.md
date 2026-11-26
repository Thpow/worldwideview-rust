# Community Water Service Area Boundaries — Final

WorldWideView Rust data-source package for `arcgis.80c6912ef14f.l0`.

ArcGIS FeatureServer layer 'Final' from 'Community Water Service Area Boundaries'. This dataset contains US public water system service areas for over 44,000 community water systems and approximately 80,000 transient and non-transient non-community water systems

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80c6912ef14f46e480f5afd807767b4b
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Water_System_Boundaries/FeatureServer
- Layer: `Final` (`esriGeometryPolygon`)
- Owner: `ahall05_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
