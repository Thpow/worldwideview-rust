# Maine Expanded Archery Areas: Expanded Archery Areas

WorldWideView Rust data-source package for `arcgis.3d7706d588fa.l0`.

ArcGIS FeatureServer layer 'Expanded Archery Areas' from 'Maine Expanded Archery Areas'. Expanded archery areas are delineated areas of the State that are open to deer hunting during the expanded archery hunting season. Wildlife Management Districts 27 and 29 are not included in this map, please refer to written descriptions of these areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d7706d588fa4188b64c7a7e8c58b632
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/MaineDIFW_ExpandedArcheryAreas/FeatureServer
- Layer: `Expanded Archery Areas` (`esriGeometryPolygon`)
- Owner: `Gabriela.Franzoi@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
