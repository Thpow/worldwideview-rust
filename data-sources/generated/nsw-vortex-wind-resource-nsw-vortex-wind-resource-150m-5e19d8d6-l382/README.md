# NSW Vortex Wind Resource — NSW Vortex Wind Resource 150m

WorldWideView Rust data-source package for `arcgis.5e19d8d62205.l382`.

ArcGIS FeatureServer layer 'NSW_Vortex_Wind_Resource_150m' from 'NSW_Vortex_Wind_Resource'. The Vortex wind resource assessment at 150 meters uses advanced modeling to provide accurate data on wind conditions, aiding in optimal site selection, energy yield estimation, and turbine placement for wind farms.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e19d8d622054721a736963c0cdcf35b
- Service: https://services-ap1.arcgis.com/s047i49VH0D2nqIM/arcgis/rest/services/NSW_Vortex_Wind_Resource/FeatureServer
- Layer: `NSW_Vortex_Wind_Resource_150m` (`esriGeometryPolygon`)
- Owner: `mike@enhar.com.au`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
