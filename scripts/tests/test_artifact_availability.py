import sys,unittest
from pathlib import Path
from unittest.mock import Mock
from urllib.error import HTTPError
SCRIPTS=Path(__file__).resolve().parents[1]
if str(SCRIPTS) not in sys.path:sys.path.insert(0,str(SCRIPTS))
from wait_for_artifact import wait_for_artifact,artifact_from_listing

class ArtifactAvailabilityTests(unittest.TestCase):
    def item(self):return {"id":12,"expired":False,"name":"synthetic","workflow_run":{"id":34,"head_sha":"a"*40}}
    def missing(self):return HTTPError("https://api.github.com/synthetic",404,"not yet visible",{},None)
    def test_exact_id_must_be_visible_in_the_downloader_run_listing(self):
        self.assertIsNone(artifact_from_listing({"artifacts":[]},12))
        self.assertIsNone(artifact_from_listing({"artifacts":[dict(self.item(),id=99)]},12))
        self.assertEqual(artifact_from_listing({"artifacts":[self.item()]},12),self.item())
        with self.assertRaises(ValueError):artifact_from_listing({"artifacts":[self.item(),self.item()]},12)
    def test_missing_listing_entry_is_retried_even_if_id_endpoint_would_exist(self):
        fetch=Mock(side_effect=[None,self.item()]);sleep=Mock()
        self.assertEqual(wait_for_artifact(fetch,12,34,"a"*40,sleep=sleep)["availability_attempt"],2)
        sleep.assert_called_once_with(2)
    def test_immediate_exact_identity(self):
        sleep=Mock();result=wait_for_artifact(lambda:self.item(),12,34,"a"*40,sleep=sleep)
        self.assertEqual(result["availability_attempt"],1);sleep.assert_not_called()
    def test_only_missing_identity_is_retried(self):
        fetch=Mock(side_effect=[self.missing(),self.item()]);sleep=Mock()
        self.assertEqual(wait_for_artifact(fetch,12,34,"a"*40,sleep=sleep)["availability_attempt"],2)
        sleep.assert_called_once_with(2)
    def test_missing_artifact_exhausts_finite_budget(self):
        fetch=Mock(side_effect=self.missing());sleep=Mock()
        with self.assertRaises(ValueError):wait_for_artifact(fetch,12,34,"a"*40,sleep=sleep,attempts=3)
        self.assertEqual(fetch.call_count,3);self.assertEqual(sleep.call_count,2)
    def test_foreign_expired_and_bad_identity_fail_without_retry(self):
        for mutation in ["id","run","sha","expired"]:
            with self.subTest(mutation=mutation):
                item=self.item()
                if mutation=="id":item["id"]=99
                elif mutation=="run":item["workflow_run"]["id"]=99
                elif mutation=="sha":item["workflow_run"]["head_sha"]="b"*40
                else:item["expired"]=True
                sleep=Mock()
                with self.assertRaises(ValueError):wait_for_artifact(lambda:item,12,34,"a"*40,sleep=sleep)
                sleep.assert_not_called()
    def test_authorization_failure_is_not_retried(self):
        fetch=Mock(side_effect=HTTPError("https://api.github.com/synthetic",403,"denied",{},None));sleep=Mock()
        with self.assertRaises(ValueError):wait_for_artifact(fetch,12,34,"a"*40,sleep=sleep)
        self.assertEqual(fetch.call_count,1);sleep.assert_not_called()

if __name__=="__main__":unittest.main()
