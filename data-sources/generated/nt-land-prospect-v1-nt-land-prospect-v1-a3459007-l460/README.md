# NT Land Prospect

WorldWideView Rust data-source package for `arcgis.a3459007bb0e.l460`.

ArcGIS FeatureServer layer 'NT_Land_Prospect_V1' from 'NT_Land_Prospect_V1'. These parcels are suitable for a solar farm and BESS project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3459007bb0e41f8a89e4907de7528b3
- Service: https://services-ap1.arcgis.com/s047i49VH0D2nqIM/arcgis/rest/services/NT_Land_Prospect_V1/FeatureServer
- Layer: `NT_Land_Prospect_V1` (`esriGeometryPolygon`)
- Owner: `mike@enhar.com.au`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
