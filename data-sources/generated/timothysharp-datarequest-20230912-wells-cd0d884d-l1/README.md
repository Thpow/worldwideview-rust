# Wells

WorldWideView Rust data-source package for `arcgis.cd0d884d3217.l1`.

ArcGIS FeatureServer layer 'Wells' from 'TimothySharp_DataRequest_20230912'. DataRequest: To Timothy Sharp from the Alaska Dept. of Environmental Conservation Correspondence: If the information is in a web map that would be great. We are looking for the boundaries of the contaminated sites on FTW - we figured it would be a layer maybe with associated ID fields for names or the HQAES #. This is something the Army stated they

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd0d884d32174a858fbc52dacff54a9a
- Service: https://services.arcgis.com/2j08Y1PuezhQEfCz/arcgis/rest/services/TimothySharp_DataRequest_20230912/FeatureServer
- Layer: `Wells` (`esriGeometryPoint`)
- Owner: `31299881@alaska.edu_uaa_geomatics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
